# Firmware update (OTA over USB or the carrier UART)

The application stages a new image into the second flash bank while running, verifies it, asks
the bootloader to swap it in and resets. The bootloader (`attinav-boot`, built on `embassy-boot`)
performs the swap page by page and **reverts to the previous image** if the new one does not
confirm itself on its first boot. A power loss at any point leaves a bootable device.

## Flash map

STM32U575RG: 1 MiB in two banks of 512 KiB, 8 KiB pages, 16-byte write granularity.

| address       | size    | region             | written by                                   |
|---------------|--------:|--------------------|----------------------------------------------|
| `0x0800_0000` |  32 KiB | bootloader         | SWD only (`cargo boot-flash`)                |
| `0x0800_8000` |   8 KiB | spare              |                                              |
| `0x0800_A000` | 456 KiB | **active** image   | bootloader (swap); SWD for development       |
| `0x0807_C000` |  16 KiB | spare              |                                              |
| `0x0808_0000` | 464 KiB | **DFU** staging    | application (`FwChunk`)                      |
| `0x080F_4000` |   8 KiB | state slot A       | application (config + calibration)           |
| `0x080F_6000` |   8 KiB | state slot B       |                                              |
| `0x080F_8000` |   8 KiB | bootloader state   | bootloader and application (`embassy-boot`)  |
| `0x080F_A000` |  24 KiB | spare              |                                              |

The map lives in `attinav-boot/memory.x` and `attinav-fw/memory.x`; both must agree. The
application reads its own partition sizes from linker symbols, so there is no second copy in Rust
code. The DFU partition is one page larger than the active one, as `embassy-boot` requires for
its swap scratch page. Everything that is ever written at run time, including the bootloader state
page, sits in bank 2, so no erase stalls the bank the code runs from. Configuration and calibration survive an update untouched.

## Producing an image

```sh
cargo fw-bin            # → target/attinav-fw.bin (raw binary, linked for 0x0800_A000)
```

The image is the plain `objcopy -O binary` of the release build. It is **not** position
independent: it only runs from the active partition, which is where the bootloader puts it. Its
CRC-32/ISO-HDLC (the zlib / Ethernet CRC, e.g. `python3 -c 'import zlib,sys;
print(hex(zlib.crc32(open(sys.argv[1],"rb").read())))' target/attinav-fw.bin`) goes into
`FwBegin`.

## Host procedure

1. `GetInfo`. Refuse to proceed when `boot_state == 1` (a trial image is still unconfirmed) or
   when a shot or stream is running (`Abort` first).
2. `FwBegin { size, crc32, version }` → expect `Ack Ok`. `InvalidArgument` means the size is zero
   or exceeds the active partition; `FlashError` that the first page of the staging area could
   not be erased (nothing has changed, the request can be repeated).
3. Send the image in order as `FwChunk { offset, data }`, `offset` starting at 0 and advancing by
   the chunk length, 1024 bytes per chunk (the maximum; every chunk except the last must be a
   multiple of 16 bytes). Wait for each `Ack` before sending the next chunk; `detail` is the number
   of KiB received so far, suitable for a progress bar. The device erases DFU pages lazily as the
   chunks arrive, so the first chunk of each 8 KiB page takes a few milliseconds longer.
   Any `Ack` other than `Ok` aborts the session on the device; start again from step 2.
4. `FwFinish` → the device reads the staged image back, checks its CRC-32 against `FwBegin`,
   marks it for swap and answers `Ack Ok`, then resets 200 ms later. `BadImage` means the CRC did
   not match or the byte count did not equal `size`; `FlashError` means the bootloader state page
   could not be written.
5. Wait for the device to come back (USB re-enumerates; expect about 7 s for the swap, see
   "Timing", plus the application's start-up, and allow 30 s before giving up). `GetInfo` must
   now report the new `firmware` version and `boot_state == 0`: the application calls
   `mark_booted` as soon as its sensor bring-up has returned, just before it serves requests.
   `boot_state == 2` means the new image failed to confirm (hard fault, hang caught by the
   watchdog) and the bootloader reverted to the previous one; that path takes the watchdog
   period (up to 16 s, or 32 s when the image hung before arming its own watchdog) and a second
   swap of the same length.

What the confirmation does and does not cover: `mark_booted` runs whatever bring-up found. An
image that hangs or faults anywhere before that point is reverted: clock and peripheral set-up,
the load of the stored state, the probe and first measurement of each triad, the accelerometer
and IMU start-up, one ADC conversion of the supply and the three coil thermometers. An image
that gets through with every sensor reported failed (`sensors_ok == 0`) is confirmed all the
same, on purpose: a board with a dead sensor must stay updatable, and the previous image would
not bring the sensor back. So after an update, check `sensors_ok` in `GetInfo` against the value
read in step 1; if a sensor disappeared with the new image, flash the previous one again.

`FwAbort` at any time before `FwFinish` discards the session; nothing persistent has changed.

Timing, computed from the data sheet (DS13737 Rev 10, Table 86, typical values) and not measured:

* Transfer. Programming one 8 KiB page takes 60.2 ms, 7.5 ms per KiB, and erasing one 1.5 ms
  (2.4 ms maximum up to 10 000 cycles). A 140 KiB image is 140 chunks over 18 pages: about 1.1 s
  of flash time, to which USB adds the request/reply turnaround of each chunk. On the UART at
  115 200 baud the line itself takes about 90 ms per chunk, so about 14 s in all.
* Swap. The bootloader swaps the **whole active partition**, 57 pages, whatever the size of the
  image, and each page costs two erases and two page programs (the old page goes to the staging
  area, the new one to the active partition): 57 × 2 × (1.5 + 60.2) ms ≈ 7.0 s. The data sheet
  figure is for a 160 MHz bus clock; the bootloader runs on the 4 MHz reset clock, where the
  code that feeds the flash is no longer negligible, so the real figure can only be longer. A
  revert is the same work again. To be measured on the first board against the 32 s watchdog.

## What protects the device

* The active image is never touched until `FwFinish` succeeded; a failed or interrupted transfer
  leaves the running firmware intact.
* The CRC is checked on the bytes **read back from flash**, not on the stream, so a flash write
  error is caught too. A flash ECC fault during the read-back also fails the check.
* `embassy-boot` swaps with a progress log in the state page; a reset mid-swap resumes it.
* The new image must call `mark_booted` once (the firmware does so when sensor bring-up has
  returned, whatever it found; see step 5); otherwise the next reset reverts. The independent
  watchdog, started by the bootloader at 32 s before the swap and re-armed by the application at
  16 s first thing in its board set-up, before the sensors are touched, turns a hung image into
  that reset even when it faults before reaching its own initialisation. The bootloader does not
  refresh the watchdog during a swap: 32 s has to cover the 7 s computed above. If a swap were
  ever cut short by it, the next boot resumes from the progress log.
* The bootloader is not updatable over the air. It is 8.5 KiB, has no sensor or protocol code and
  should never need to change.

## Development flashing (SWD)

```sh
cargo boot-flash            # bootloader, once per board (or when memory.x changes)
cargo run --release         # application through probe-rs, with defmt logs
```

`probe-rs` writes the application straight into the active partition. The bootloader state page
is left as it was; if a previous OTA left it in "swap" state, the first boot of the SWD-flashed
image is treated as the trial boot and confirms itself as usual.
