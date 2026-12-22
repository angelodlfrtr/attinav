# Attinav Rev A firmware

Rust / [Embassy](https://embassy.dev) firmware for the Attinav cave-survey module
(STM32U575RGT6, three PNI RM3100 magnetometer triads, two Murata SCA3300 accelerometers, one TDK
ICM-42688-P motion gate, Pt1000 coil thermometers). It takes "point and shoot" station
measurements — azimuth, inclination, roll with quality flags — serves them to a host over USB or
the carrier UART, calibrates itself on the device, and updates itself over the same links.

Hardware design notes: `hardware/kicad/README.md` and `ROADMAP.md`. Wire protocol: `PROTOCOL.md`.
Over-the-air update: `OTA.md`.

The board also carries a Murata SCH16T-K20 gyro on the accelerometer bus. The firmware does not use
it: it is held in reset (`GYRO_RST` low) and deselected from boot on, there is no driver for it and
the protocol carries no data from it. It stays powered in that state; it is not in a low-power
operating mode.

## Layout

```
software/firmware
├── attinav-core      no_std, host-tested: maths, survey geometry, calibration model, LM solver,
│                     quality flags, protocol codec, flash record framing
├── attinav-sensors   async embedded-hal drivers: rm3100, sca3300, icm42688, and the one-triad-at-a-time
│                     magnetometer sequence (host-tested with mocks)
├── attinav-fw        the application (Embassy, STM32U575)
├── attinav-boot      embassy-boot bootloader (swap + rollback)
├── flake.nix         development shell (toolchain, probe-rs, flip-link, binutils, dfu-util, picocom)
├── rust-toolchain.toml
└── .cargo/config.toml  default target, probe-rs runner, cargo aliases
```

`attinav-core` and `attinav-sensors` have no dependency on the MCU and are reused as-is by the
desktop client (`software/client`, feature `std` + `serde`).

## Building

`make help` lists the common operations (`make check` runs formatting, lints, tests and both
builds; `make flash`, `make bin`, `make size`, …). Every target enters the Nix dev shell by
itself when run from outside it. The underlying commands:

The flake pins the toolchain and every tool. The sources are tracked in git; `path:` makes the
shell see files that are not committed yet as well:

```sh
cd software/firmware
nix develop path:$PWD           # or `direnv allow` (.envrc)

cargo build --release           # firmware for thumbv8m.main-none-eabihf
cargo run --release             # flash through the Tag-Connect SWD pads and stream defmt logs
cargo boot-flash                # build + flash the bootloader (once per board)
cargo fw-bin                    # raw image for an OTA update → target/attinav-fw.bin
cargo fw-size                   # section sizes

cargo test-host                 # unit tests of core + sensors on the host (56 tests)
cargo lint                      # clippy, pedantic + nursery, -D warnings, firmware target
cargo lint-host                 # same for the libraries incl. their tests
```

Release profile: `opt-level = "s"`, fat LTO, one codegen unit, debug info kept for defmt (never
reaches the flash image). Current size: ~138 KiB text, ~100 KiB static RAM (frame queues,
decoders, record buffers) out of 256 KiB used.

## Runtime architecture

Single-core thread-mode executor, three tasks:

| task        | module      | role                                                                 |
|-------------|-------------|----------------------------------------------------------------------|
| `main`      | `engine`    | owns the sensors, flash state and protocol semantics; one cooperative loop |
| `usb_task`  | `link`      | CDC-ACM; COBS decoder → `INBOUND` channel, `OUT_USB` channel → bulk IN |
| `uart_task` | `link`      | LPUART1 with DMA ring buffer; same framing                           |

Boot: bootloader (watchdog 32 s, swap/revert) → clocks (HSI → PLL 160 MHz, HSI48 + CRS for USB) →
peripherals, watchdog re-armed at 16 s, USB →
load config + calibration from flash (defaults when absent) → start the UART at the stored baud
rate → power the triads, probe every sensor, cut the coil supplies again → confirm the image to
the bootloader → serve requests.

Request handling is strictly sequential. Long operations keep the device responsive:

* a **shot** measures the triads one at a time (polled RM3100 measurements, data-ready on EXTI),
  reads the SCA3300s and the IMU in the gaps between two measurements, checks the inbound queue
  between magnetometer samples (`Abort` and `Ping` are honoured, anything else gets `Busy`) and
  pets the watchdog every sample;
* a **solve** runs one Levenberg–Marquardt iteration per step and yields to the link tasks between
  steps (the Cortex-M33 has no double-precision FPU; a full 56-shot solve takes seconds);
* **streaming** is driven by a ticker inside the main `select`, so requests are still served.

Unsolicited frames are dropped on a link whose outbound queue is full; replies wait for room.

## Shot pipeline

1. Optional cycle-count change on the triads, Pt1000 + VDDA reading.
2. Assert `QUIET` (open drain to the carrier: no BLE, backlight fixed, converters steady), wait
   `quiet_lead_ms`.
   The status LED is switched off, and the AVDD switches of the working triads are closed during
   that wait (20 ms settle).
3. Acquire `mag_samples` rounds. In a round each triad in turn is started alone, left to
   integrate with both SPI buses idle, then read; the two accelerometers and the IMU are read
   just before each triad starts (at most `acc_rate_hz` times a second) and once more at the end.
   Means and sample standard deviations accumulate in Welford form; the largest excursion of the IMU gyro rate from its mean over the window is kept.
4. Cut AVDD to the triads, release `QUIET`, evaluate (`attinav_core::quality::evaluate`): temperature-interpolated affine
   models per sensor, triad agreement (the closest pair is fused when one disagrees), norm and dip
   checks against the stored or external reference, noise, motion → `ShotResult` + flags.

### Magnetic hygiene of the acquisition

The sequence implements the hardware's rules (`hardware/kicad/README.md`, "Magnetic hygiene
rules", 5 and 8, and the per-triad AVDD switches); `attinav_sensors::multiplex` owns the order and
its host tests check it.

* **One triad at a time.** An RM3100 drives its coils while it measures. A triad is started only
  after the previous one has been read.
* **Nothing toggles while a triad integrates.** Between a start command and the data-ready edge
  no SPI transaction is issued on either bus and the LED is off. Accelerometer and IMU reads, the
  result read-out and the look at the inbound queue all happen in the gaps. USB and UART traffic
  is not gated: replies and log frames may still leave during an integration.
* **Coils unpowered outside an acquisition.** AVDD of the three triads is on only during a shot,
  a calibration shot or a magnetometer stream; the registers are retained on DVDD. AVDD is not
  cycled per sample: an idle `MagI2C` does not drive its coils, the TPS22917 needs about 4 ms to
  turn on with its 1 nF slew capacitor (TI SLVSDW8B §7.6: 3.8 µs/pF typical at 3.6 V,
  given for the capacitor between CT and VIN, which is how it is wired since 2026-12-21) and PNI gives no analogue start-up time, so cycling it
  inside a shot would add a settle time and a possible power-on transient to every one of the 300
  measurements without making anything quieter. After a power-on the first round is discarded.
  When the firmware cuts a triad the switch now discharges `AVDD_SW` through its internal
  resistance (QOD tied to VOUT, 2026-12-21).
* **Slow edges.** SCK, MOSI and the chip selects run at the lowest GPIO speed (see `board.rs`).

Timing at the defaults (cycle count 400, 100 samples), from the datasheet rate of
`88 000 / cycle_count` axis measurements per second, not yet measured on a board:

| step                                             | time      |
|--------------------------------------------------|-----------|
| AVDD settle, overlapping `quiet_lead_ms` (20 ms) | 20 ms     |
| discarded first round after power-on             | ≈ 41 ms   |
| one triad: integration 13.6 ms + read-out, accelerometer and IMU reads | ≈ 14 ms |
| one round of three triads                        | ≈ 42 ms   |
| 100 rounds                                       | ≈ 4.2 s   |
| whole shot                                       | ≈ 4.3 s   |

This is three times the 1.4 s of a simultaneous read. Hand tremor over the longer window is
averaged like before and the motion gate brackets every integration; where the time matters,
lower `mag_samples` or the cycle count rather than measuring the triads together.

## Calibration

Heeb / DistoX procedure: 14 directions × 4 roll angles, no reference direction needed. The solver
(`attinav_core::solver`) fits accelerometer 1 and triad 1 jointly (offsets, full matrices, dip;
the roll axis of each group defines the laser axis, so sensor-to-laser tilts are calibrated),
rejects outlier shots, then fits each remaining sensor against that pair. Synthetic instruments
calibrate to the sensor noise floor (≈ 0.03° azimuth, 0.006° inclination RMS; see
`attinav-core/examples/montecarlo.rs`). Up to four temperature sets are stored; shots interpolate between the two sets
bracketing the sensor's current temperature. The whole calibration plus the configuration lives in
two alternating flash slots with a CRC-32 and a sequence number, so a reset during a write never
loses the previous record.

## Non-volatile state and updates

See `OTA.md` for the flash map, the update procedure and the rollback guarantees. In short: the
application stages the new image into bank 2, verifies its CRC from flash, marks it and resets;
the bootloader swaps and reverts if the new image never confirms.

Flash ECC: a quad-word whose programming was interrupted raises an NMI when read. Both the
application and the bootloader clear the flag; the application treats the affected slot or staged
image as invalid instead of resetting in a loop.

## Logging

defmt over RTT (`cargo run --release`, `DEFMT_LOG=debug` in the shell). Engine-side `warn` and
state-change `info` records are also sent to the host as `Log` frames (`hostlog.rs`), so the
client console shows sensor faults and flash or update problems without a probe attached. `info` for state
transitions, `warn` for every sensor or flash problem, `debug` for dropped frames. Nothing in the
shot path allocates or panics on bad input; the only panics left are `StaticCell` double-inits
(programming errors) and `unwrap!` on task spawning.

## Conventions

* Pedantic clippy is enforced; opt-outs are workspace-wide in `Cargo.toml` with the reason, or
  per site with `#[allow(..., reason = "...")]`.
* Every public item is documented (`missing_docs = warn`).
* Hardware facts (pins, clocks, timings) live in one place each: `board.rs` for pins and clocks,
  the drivers for register maps and timings, `memory.x` for the flash map.
* The protocol document is normative; add a round-trip test for any new message.

## Status

Builds, lints and tests clean (2026-12-21). Not yet run on hardware: no Rev A board has been
built. Things to verify on the first board, in order: USB enumeration and defmt output,
sensor identity bits in `Info.sensors_ok` (for a triad the bit means that the cycle count
written at power-up read back unchanged, which is what proves a MagI2C answers on that chip
select, and that one measurement then raised data-ready within 600 ms and was not zero on all
three axes, which is the only part that involves the switched AVDD; whatever fails is logged and
leaves the bit clear), the `REVID` each
triad reports (logged only: a warning when it is not `0x22`; PNI's manual, Doc 1017252 section
5.6.3, names the register and gives no value, so the driver only refuses `0x00` and `0xFF`, a
dead bus — note the value read),
that both SCA3300 really are in the selected mode (read the mode back, or check the scale
against 1 g: the driver now waits 5 ms after the software reset where it waited 1 ms; Murata
asks for at least 3 ms, Doc 3165 Rev 3 Table 11 step 3, and a part that missed the mode command
stays in mode 1 with a passing status), Pt1000 readings against a thermometer (expect an offset
that is constant for a board, not agreement: the divider is fed from `+3V3` and computed with its
nominal value, and a supply 1 % off nominal moves the result by about 1.1 % of the resistance,
11 Ω or close to 3 °C; `attinav-core/src/pt1000.rs`), the raw sign of
every magnetometer axis on every triad (nose north and level: X > 0, Y ≈ 0, Z > 0; the full table
and what each failure means are in `hardware/kicad/README.md`, "Magnetometer coil polarity" — do
this before any calibration, which would silently absorb two inverted axes), the sign of the
accelerometer Z (board flat, component side up, at rest: the device Z of both SCA3300 reads
about +1 g by the datasheet, Murata Doc 3165 Rev 3 Table 9, and the value the firmware hands to
the solver and puts on the wire reads about −1 g, because `Accels::read` negates Z to make the
part's left-handed axes right-handed; if it reads +1 g the negation is wrong), raw streaming
noise at cycle count 400, a shot with `NO_QUIET`, then a full calibration. For the acquisition
sequence: the real duration of a round, that the first sample after the coils are powered does not
differ from the later ones (settle time and discarded round), SPI signal integrity at the lowest
GPIO speed, and the level of `UART_RX` with no carrier attached.

Added by the firmware review of 2026-12-21. Each item is something the code now assumes from a
data sheet or from library source and that only a board can confirm:

* **If the MCU looks dead, check `+3.3VA` first** (test pad TP8). Both images wait for the
  analogue supply monitor before anything else: `embassy_stm32::init` enables it and spins on
  `PWR_SVMSR.VDDA1RDY` with no time limit (embassy-stm32 0.6.0, `src/lib.rs`, the
  `enable_independent_analog_supply` default). In the bootloader that loop sits before the
  watchdog is started, so with R28 open or `+3.3VA` absent there is no USB, no defmt line, no
  LED and no reset: it looks exactly like a dead MCU. SWD still attaches.
* **Option bytes.** Read `FLASH_OPTR` once with the probe (`0x4002_2040`). The flash map
  needs `DUALBANK` (bit 21) set and `SWAP_BANK` (bit 20) clear: the staging area and the state
  slots are addressed as bank 2 from `0x0808_0000`, and embassy-stm32 (built with its
  `dual-bank` feature) erases by bank and page number without looking at the option bits. ST's
  production value `0x1FEF_F8AA` has both as needed (RM0456 Rev 7, `FLASH_OPTR`); a part that
  reads otherwise must be reprogrammed before the first update or the first `SetConfig`.
* **SCA3300 frame gap.** The driver asks for 40 µs between two frames so that at least one whole
  30.5 µs timer tick elapses; Murata requires 10 µs with chip select high (Doc 3165 Rev 3,
  Table 8). On a scope the gap on `CS_ACC1` / `CS_ACC2` should be between 30 and 61 µs plus the
  SPI set-up time, never under 10 µs.
* **Triad without AVDD.** `Mags::power_up` now takes one measurement per triad and marks the
  triad failed when data-ready does not come or the result is zero on every axis. PNI does not
  say what a `MagI2C` does without AVDD. Open one `AVDD_ENx` line or one switch output
  and confirm that the triad's bit in `sensors_ok` clears and that the log names it; note which
  of the two symptoms it was.
* **Motion gate.** `gyro_peak_dps` is the excursion of the gyro rate from its mean over the shot
  (`attinav_core::stats::PeakDeviation3`), so the zero-rate offset no longer counts as motion.
  Stream `IMU_GYRO` at rest and note the offset per axis (±0.5 °/s allowed by TDK DS-000347
  Rev 1.6, Table 1; 131 LSB per °/s); then check that shots at rest report a peak well under
  the 0.5 °/s threshold and that a tap on the housing during a shot sets `MOTION`. Known blind
  spot: a rotation at a steady rate for the whole window is taken for offset.
* **ADC.** The boot log now carries one line with VDDA and the three coil temperatures, read
  before the image is confirmed. VDDA should be 11 to 16 mV under `+3V3`. The sampling time is
  the longest setting, 814 ADC clock cycles at 16 MHz (50.9 µs; the HAL constant is named
  `CYCLES160_5`, see `sensors.rs`), which makes one `Temps::read` about 13 ms of busy waiting:
  time it once.
* **Shot duration** against the estimate the client uses for its progress bar and time-out
  (`shotDurationMs` / `shotTimeout`: three integrations per sample at 3 · CC / 88 000 s each),
  at cycle counts 30, 400 and 4000. The rate above CC = 200 is extrapolated from PNI's table;
  the 600 ms data-ready limit assumes about 136 ms at CC = 4000.
* **Swap time** of an update, from reset to USB enumeration, and of a deliberately broken image
  back to the old one. Computed at about 7 s each from the data sheet (`OTA.md`, "Timing"); the
  bootloader's watchdog allows 32 s and is not refreshed during the swap.
* **DTR.** The firmware sends nothing on USB until the host asserts DTR. The client now asks for
  it explicitly when it opens the port; confirm on Windows and macOS that `GetInfo` is answered
  (Linux asserts DTR on its own).
* **Flash ECC flags.** `ecc::take_fault` now also clears `ECCC`, because a pending corrected
  error keeps the flash from reporting an uncorrectable one (RM0456 Rev 7, flash ECC section).
  Not testable without a torn write; if a store or update problem is ever chased, read
  `FLASH_ECCR` first.
* **RM3100 continuous mode** is not used. If it ever is, check the `CMM` value on a board first:
  PNI's register table says `0x71`, its own example `0x79` (comment on `CMM_CONTINUOUS_XYZ`).

Two smaller points from the review of 2026-12-21, recorded so they are not rediscovered:

* `IMU_INT` (ICM-42688 INT1, PC9) is read with no pull resistor, so the line floats until the
  IMU has been configured to drive it. Left as it is; to be looked at on the first board.
* `VREFINT_CAL` sits at an odd address in system memory. It was read as an aligned `u16`; it is
  now read unaligned (`sensors.rs`, `Temps::new`). Fixed, not yet run on hardware.
