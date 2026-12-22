# Attinav Rev A — roadmap

Sequence, status and decisions for the Rev A board.
Technical rationale lives in [README.md](README.md) — this file is the plan.

**Scope: this repo covers the AHRS sensor module only.** Not a complete instrument.
The carrier (BLE, screen, buttons, battery), the laser board and the housing are
separate and **not designed here**. Where they affect the module they are recorded as
[Housing and system requirements](#housing-and-system-requirements) — an interface spec
the module depends on, not a design. See also
[Possible carrier roles](#possible-carrier-roles).

---

## Decisions taken

| Decision | Choice | Notes |
|---|---|---|
| Approach | **Full 3× board directly**, no 1× prototype | Risk shifted into the design — see [Risk register](#risk-register) |
| Magnetometer | 3× PNI RM3100 sensor suite | Gradiometry + voting |
| Accelerometer | 2× Murata SCA3300-D01, Mode 4 | `\|a\|=1g` is a free third vote |
| MCU | **STM32U575RGT6** (LQFP-64, non-Q = LDO only; LCSC C5270980), U585RIT6 pin-identical drop-in; **no SMPS, no inductor** | **On-device calibration is a requirement, not a fallback.** The SMPS is a switching regulator — forbidden by the no-buck rule, and moot since the core sleeps during integration. Non-Q preferred; a Q variant is acceptable wired LDO-only per AN5373, since non-Q LQFP-64 (RIT6) is out of stock at LCSC |
| Gyro | 1× TDK ICM-42688-P + 1× Murata SCH16T-K20 | ICM: motion gating only, not azimuth. SCH16T (added 2026-12): dynamic attitude reference for ROV use — see 1.6 |
| Not used | SCHA63T, DRV425, ADXL355, LM94021, crystal, **2× TMP117**, **PMOS `/EN` gate** | Reasons in README. TMP117: the SCA3300 die sensor is the correct compensation source. PMOS: the LDO's EN pin does the job |
| PB5 (U9 pin 57) | **Tied to GND** (2026-12-21) | Left floating, a high level on PB5 can switch a 5.1 kΩ pull-down onto PA15 = `QUIET` after reset (DS13737 Rev 10, Table 26, note 4) — see Phase 4, MCU pin table |
| 3D scan / LiDAR integration | **Parked** | Carrier-level feature, needs no module changes |
| Smartphone | **Bench tool + reference source only** | Magnetic screening and IGRF/solar lookup. **No app to be written** — on-device solving makes it redundant, and the cave ecosystem is Android |
| Surface finish | **OSP** — **never ENIG** | Nickel is ferromagnetic. JLCPCB 6-layer offers only OSP or ENIG, so OSP is both the rule and the only option |

---

## Phase 1 — Resolved

> **Assumed instrument context** (not designed here, see
> [Housing and system requirements](#housing-and-system-requirements)): a self-contained
> handheld, ~175 × 48 × 28 mm, zoned front-to-rear as laser → magnetometers →
> module electronics → carrier → battery. **If that zoning changes, revisit 1.1 and 1.2.**

| # | Decision | Resolution |
|---|---|---|
| 1.1 | Board outline | **110 × 40 mm, 6 layers, 1.6 mm** |
| 1.1b | Mechanical datum | **Flat seating face + 2 dowels at opposite ends of the long axis** (L ≥ 30 mm), plus clearance holes for clamping screws |
| 1.2 | Coil cluster placement | **Non-collinear triangle in the forward zone**, ~40–50 mm long baselines |
| 1.3 | Carrier interface | **UART over 8-pin 1.0 mm latching FFC**, interleaved-ground pinout; USB direct to the MCU on a JST SH pigtail header, separate. Compliant link is **required** by the bonded datum |
| 1.4 | Supply from carrier | **5 V**, local low-noise LDO to 3.3 V |
| 1.5 | Accelerometer count | **2** |
| 1.6 | Gyro | **Keep** — 1× ICM-42688-P; **added 2026-12:** 1× SCH16T-K20 for dynamic attitude |

### 1.1 / 1.2 — Floorplan

One rigid PCB, 110 × 40 mm, spanning the non-conductive nose into the machined chassis.

```
  x=0                                                        110 mm
    ┌──────────────────────────────┬──────────────────────────────┐
    │                              │                              │
    │   [A]                        │                              │  40
    │          (o)                 │   [G1][G2]          (o)      │  mm
    │   [B]              [C]       │   [U585]   [LDO] [USB-C][FFC]│
    │                              │                              │
    └──────────────────────────────┴──────────────────────────────┘
      POM/PEEK nose (non-conductive)   machined aluminium chassis
      x = 0 … 55  magnetometers        x = 55 … 110  electronics
      A–B 25.0 mm, A–C / B–C 33.9 mm   datum dowels 52.2 mm apart
                                                          carrier end →
```

**As laid out (2026-12-20).** The sketch above is the concept; its x axis is board **Y**
in KiCad (nose tip y = 40, nose/chassis boundary y = 95, carrier end y = 150, board x
120–160). Along that axis the chassis half now reads: triad C electronics → accelerometer
row with the IMU between (y ≈ 104–113) → MCU (140.0, 120.5) → SCH16T gyro (143.0, 134.0)
→ FFC connector (140.0, 143.25) with its mouth at the rear edge. USB is the JST SH
header on the west edge at y = 136, not a USB-C receptacle. An independent placement
review on 2026-12-20 kept this zone order (gyro ≥ 35 mm from coil C and clear of the
accelerometers, FFC at the rear) and reworked the blocks inside it.

Measured on the board file on 2026-12-20, from footprint positions:

| Quantity | Value | How |
|---|---|---|
| Baseline A–B | **25.0 mm** | centroid of the three coil origins of each triad (A = L1–L3, B = L4–L6, C = L7–L9); the MagI2C origins U2/U4/U6 give the same figures |
| Baseline A–C, B–C | **33.9 mm** each | same; C is 12.5 mm across and 31.5 mm along the board from A and from B |
| Dowel span | **52.2 mm** | H1 (126, 100) to H2 (154, 144), the two holes the schematic names `DowelHole`. They sit on a diagonal of the hole rectangle: 44.0 mm along the board, 28.0 mm across. H3 and H4 are the clamping-screw holes on the other diagonal |
| Triad C coils to the nose boundary | 11.2 mm | last coil body edge at y = 83.75, boundary at y = 95 |
| Nearest hole to a coil | H1 at 19.3 mm, H3 at 21.6 mm | hole centre to coil body, both to triad C |

Both dowels are in the chassis half (y = 100 and y = 144); the sketch shows one in the
nose, which is not what was built.

**Keep it one board.** The coils' orientation relative to the datum is then fixed by the
FR4 itself, with no mechanical interface to drift.

**Orient every triad with its MagI2C on the chassis (+x) side of its coils.** Each triad is
an **8 × 20 mm block** — coils (8 × 8) + ≥5 mm gap (PNI: caps away from coils) + ASIC and
decoupling (7 × 7). With the ASIC toward the chassis, triad C's envelope can end exactly
at the nose boundary (x = 55) while its **coils end at x ≈ 43, leaving 12 mm of clearance
to the aluminium** — satisfying H1's ≥10 mm without moving the boundary. It is also the
right choice for SPI routing, since all three ASICs then face the MCU. A and B side by
side at the nose tip and C on the centre line further back give, as placed: A–B 25.0 mm,
A–C and B–C 33.9 mm, dowel span 52.2 mm, θ = 0.013° for a reamed fit (δ = 0.006 mm, see
1.1b). The planning figures this paragraph used to quote (A–B 28.0, A–C 35.8, L 44.0 mm,
θ 0.016°) were a placement calculation made before layout; C's coils end 11.2 mm from the
boundary, not 12.

Place `[G1] [G2]` adjacent so they share temperature and mechanical stress — that makes
their disagreement a meaningful fault signal rather than a thermal artefact.

### Why 110 × 40 — and why it is not a minimum

**Two different floors apply, and an earlier version of this section conflated them.**
Each triad is an 8 × 20 mm block (see the orientation note above), and the hybrid housing
puts the dowels in the chassis zone only, so two *serial* length requirements stack:

- **Accuracy-only floor ≈ 65 × 40 mm** — dowel span L ≥ 30 mm in the chassis zone plus one
  triad length in the nose. Gradiometry would be crippled (A–C ≈ 15 mm, ~1.5× margin).
- **Useful-gradiometer floor ≈ 90 × 40 mm** — A–C ≥ 30 mm (3× margin on the 210 nT/m
  threat) needs a ~48 mm nose, and L ≥ 30 mm needs a ~41 mm chassis. **35 mm width does
  not work** at any reasonable length: A–B drops to 23 mm and L falls short.
- **110 × 40 chosen** — ~20 mm of length slack over the gradiometer floor. As placed:
  A–C = 33.9 mm, 3.4× margin, dowel span 52.2 mm. Raw component utilisation is only ~27 %, so *area* is not the
  constraint — *length* is, because the two requirements are serial.

A **one-piece aluminium housing** (acceptable since H1 was downgraded) lets the dowels
span the whole board, removing the chassis-zone constraint; the floor then drops to
roughly 75 × 40 mm.

Nothing in the error budget improves above the accuracy-only floor:

| Error term | Contribution | Scales with board size? |
|---|---|---|
| Mag noise (averaged) | 0.014° | **No** — sensor + averaging only |
| Mag calibration residual | 0.057° | **No** — calibration quality |
| Tilt error × tan 63° | 0.069° | **No** — accel temperature calibration |
| Mag↔accel misalignment | 0.030° | **No** — PCB rigidity |
| Sight-axis alignment | 0.030° | **Partly** — via dowel separation *L* |

**You cannot buy accuracy with board area.** The accuracy levers are multi-temperature
calibration (biggest), the housing datum and thermal mass, distance from the battery (a
*housing* length, not a board dimension), and layout hygiene.

**What does scale is anomaly detection** — a capability, not an accuracy term, and the
module's distinguishing feature. Averaged differential noise between two clusters is
~2.1 nT, so the resolvable gradient is 2.1 nT / baseline:

| Baseline | Gradient floor |
|---|---|
| 20 mm | 105 nT/m |
| 35 mm | 60 nT/m |
| 50 mm | 42 nT/m |

An anomaly producing **35 nT is exactly 0.1°** — the whole azimuth budget. From 0.5 m
that is a gradient of ~210 nT/m: only **2× margin at a 20 mm baseline, 5× at 50 mm**.
So 40–50 mm baselines are worth paying board length for.

Three caveats on these numbers:

- **The 2.1 nT figure assumes averaging works cleanly.** At cycle count 200 the RM3100's
  LSB is ~13 nT, comparable to its noise, so quantisation limits how far averaging gets
  you. Use a **higher cycle count (400+)** during the shot so the LSB sits well below the
  noise. Treat 2.1 nT as optimistic by ~2× otherwise.
- **Gradiometry only sees *nearby* iron.** A distant large mass or iron-bearing stratum
  produces a near-uniform offset with negligible gradient — invisible at *any* baseline.
  That case is caught by **|B|-vs-IGRF and dip-vs-IGRF**, which must ship alongside. See
  [README → Use the redundancy actively](README.md#use-the-redundancy-actively-in-firmware).
- On a 40 mm-wide board the **transverse baseline is capped at ~25 mm**, so the gradiometer
  is anisotropic — gradients across the short axis are detected less sensitively.

Also note this supersedes rule 4 ("spread as widely as the board allows") in
[README → Magnetic hygiene rules](README.md#magnetic-hygiene-rules). Averaging makes
baseline a soft constraint; **distance from the battery and laser is the hard one.**

If the housing forces a shrink: down to ~90 × 40 mm costs only ~4 mm of A–C baseline
(3.4× → 3× margin) and nothing in the error budget. Below that, with the hybrid housing,
either the dowel span or the gradiometer baseline must give — and keep the width at 40 mm
either way.

### 1.1b — Datum (corrected)

The error budget allocates **0.03° to sight-axis alignment**. Two locating features
separated by *L*, each with radial clearance δ, permit a rotation of **θ ≈ 2δ/L**:

| Fit | δ | L = 52.2 mm (as placed) | L = 28 mm (across the width) |
|---|---|---|---|
| Reamed + ground dowel (H7/h6) | 0.006 mm | **0.013°** | 0.025° |
| Machined, loose | 0.02 mm | 0.044° | 0.082° |
| M2 clearance hole only | 0.15 mm | 0.33° | 0.61° |

The table is θ = 2δ/L recomputed on 2026-12-20 for the spans on the board; the earlier
columns, headed 43 mm and 25 mm, did not all follow from the formula.

**So: dowels locate, screws only clamp.** And — correcting the earlier floorplan — the
dowels go at **opposite ends of the long axis**, not straddling the accelerometers. As
placed they are H1 and H2, on a diagonal, 52.2 mm apart. Whatever bears on the board at
the four holes is limited to 5.0 mm across (requirement H14).
Straddling the accelerometers across the 40 mm width gives L = 28 mm with the hole pattern
used, which even with a reamed fit lands at 0.025°, consuming most of the allocation for no
reason.

Plus a **flat seating face** against the chassis for out-of-plane constraint, which
dowels cannot provide.

Dowels must be **non-magnetic** — brass or ceramic.

### 1.3 — Interface

| Signal | Direction | Purpose |
|---|---|---|
| 5 V | carrier → AHRS | power |
| GND | — | — |
| UART TX / RX | bidirectional | commands + shot data |
| `/EN` | carrier → AHRS | power gate — **drives the LDO's EN pin**; no PMOS switch |
| `QUIET` | **AHRS → carrier** | open-drain, asserted during magnetic integration |

Six signals on an **8-pin, 1.0 mm pitch FFC with flip-latch connectors on both boards**.
The two spare positions are spent as grounds:

```
 1    2    3    4    5    6    7    8
GND  5V  GND   TX   RX  /EN QUIET GND
```

5 V sits between two grounds so its return is adjacent on both sides and the supply
current loop is as small as the cable allows; the UART pair is flanked from the power pin.
1.0 mm over 0.5 mm: more robust, inspectable, and eight positions is all that is needed.
The module-side connector, Molex 200528-0080 (LCSC C6074066), is an **Extended** part at
JLCPCB, not a Basic one.

**Why a compliant link is required, not merely convenient.** Housing path 2 bonds the board
to the chassis and captures its position by calibration. Anything that afterwards moves or
stresses the board corrupts the sight-axis alignment — so the interconnect must not be a
rigid bridge through which carrier flex, screen presses, battery weight or assembly
tolerance reach the bonded board. That one requirement decides the options:

| Option | Verdict | Why |
|---|---|---|
| Castellated edges (module soldered onto the carrier) | ✗ | Carrier becomes the structural reference: laser→chassis→carrier→solder→AHRS through a flexing board. Also puts carrier copper and return currents under the coil zone |
| Pin headers / stacking sockets | ✗ | Rigid coupling; friction contacts go intermittent under knocks; mating force loads the bonded board; fixes the stack height; 8–11 mm tall. Bench SWD only |
| Mezzanine (Hirose DF40, Molex SlimStack) | ✗ | Same rigid coupling, plus ±0.1 mm parallelism between a bonded board and a separately mounted carrier. 0.4 mm pitch is unreworkable. Overkill for 6 signals |
| **FFC / FPC jumper** | **✓ primary** | Compliant; bends, so it works whether the carrier sits in-line or stacked above the electronics zone; adjacent conductors give a tight loop; latching variants hold under vibration; ~1.5 mm tall |
| **JST GH 1.25 mm latching harness** | **✓ alternative** | Equally compliant, more shock-tolerant, routes anywhere; bulkier (~4 mm), hand-crimped, and the 5 V/GND pair must be twisted to keep the loop small |

Rigid-flex (AHRS + carrier as one assembly) is the best answer if this ever becomes a
product, but it couples both board designs into one revision cycle and the carrier is out
of scope here.

Switch to JST GH only if the cable path turns out awkward or ruggedness matters more than
height — it is a legitimate choice, not a fallback.

**Connector metalwork:** some FFC connectors carry stainless-steel reinforcement nails;
JST GH has none. At 55+ mm from the coils and fixed, it is calibratable and nearly
negligible — but given a free choice, pick an all-plastic-body FFC part. Strain relief and
cable routing are housing requirement H13.

**UART, not SPI** — a shot is tens of bytes, so bandwidth is irrelevant. UART needs fewer
pins, survives a cable better, and is trivially debuggable. SPI would make the carrier
poll as master for no benefit.

`QUIET` is an **output** from this board: only the module knows when it is integrating.

**USB goes direct to the MCU's USB OTG FS**, not through the carrier — the
calibration raw-stream path and standalone bench interface. Physically a **JST SH 4-pin
pigtail header, not a USB-C receptacle** (steel shell) — see Phase 4.

### 1.4 — Supply

**PSRR decides it.** The carrier rail will be noisy: backlight boost, BLE current bursts,
laser firing. An LDO from 5 V rejects that; an LDO in dropout from 3.3 V passes it
straight to the sensors.

Secondary: TPS7A20 dropout ~200 mV, so 3.3 V in delivers ~3.1 V — marginal against the
SCA3300's 3.0–3.6 V window.

The carrier boosts from Li-ion to make 5 V. That boost is a magnetic source but sits on
the far board and switches at MHz (out of band), and the LDO rejects its in-band envelope.
**Document the AHRS current draw** so the carrier can size it.

### 1.6 — Why keep the gyro

Accelerometers cannot detect rotation about the gravity vector — gravity is invariant under
it. But the **magnetometer time-series can**, since B rotates in the body frame, so the
gyro is *not* the only yaw-motion detector. Its genuine value is narrower but real: it
detects motion **when the magnetic field itself is disturbed or changing**, at higher
bandwidth, and independently of both other sensors — precisely the situation where the
magnetometer-based check is least trustworthy. €8 and 2.5 × 3 mm for an independent
motion-validity flag on every shot.

**Second gyro, 2026-12: Murata SCH16T-K20.** A new requirement, not a change of mind on
the above: the module is also to be a dynamic attitude reference (ROV use), which the
ICM-42688-P cannot carry — about ten times the noise, and a bias that drifts within
seconds once the magnetometers are disturbed. The ICM stays for motion gating at under
1 mA. The SCH16T contributes nothing to static azimuth or inclination.

### Stackup

| Layer | Assignment |
|---|---|
| F.Cu | signal + components |
| In1.Cu | GND |
| **In2.Cu** | **+3.3 V** |
| **In3.Cu** | **GND** |
| In4.Cu | GND |
| B.Cu | GND + spill signals |

The dielectric is asymmetric, with **In2/In3 at 0.1 mm** for plane capacitance.
**No pour keepout**: keep GND under the coils and manage return paths
instead.

---

## Housing and system requirements

**Not designed in this repo.** This is the interface spec the module depends on — what
the housing, carrier and laser must provide for the error budget to hold. Record it here
so the constraints are not lost, and hand it to whoever builds the instrument.

### Hard requirements

| # | Requirement | Why |
|---|---|---|
| H1 | *Preferred, not blocking:* non-conductive section (POM/PEEK) over the magnetometer zone, ≥10 mm clearance to any aluminium | Eddy currents — **downgraded to low risk**, PNI is silent on non-ferrous metal. See [below](#h1--the-eddy-current-problem) |
| H2 | **Machined aluminium chassis recommended** — flat seating face + 2 dowel bosses, L ≥ 30 mm. **The hard requirement is dimensional *stability*, not locating precision** | With the board bonded (H12) and the sensor→sight-axis transform calibrated, dowel clearance is irrelevant; only later movement matters. **JLCPCB drills to ±0.075 mm position, so the PCB's own holes cannot be precision locators** — bond + calibrate is the working path. See [below](#the-housing-requirement-corrected) |
| H3 | **Non-magnetic dowels** — brass or ceramic | Hard iron close to the coils: as placed, dowel hole H1 is 19 mm from the nearest coil of triad C (H2 is 62 mm away). The same applies to the screw in H3, 22 mm from that triad |
| H4 | **No speaker, no vibration motor, anywhere.** Audible feedback only via a **piezoelectric element** — verify the part is genuinely piezo, not an electromagnetic buzzer sold as one | Permanent magnets, and the motor's **moves** — not calibratable |
| H5 | **Captive LiPo pouch cell, not an 18650** | 18650s have **steel cans**. Pouch cells use aluminium laminate |
| H6 | Battery **rearmost**, ≥100 mm from the coil zone | Its current varies with load |
| H7 | Battery **not user-removable** | Swapping changes its hard-iron signature → voids calibration |
| H8 | **Laser doweled to the same chassis** as the module, optical axis inline | One interface each; the budget multiplies interfaces |
| H9 | Laser can ≥10 mm from the nearest coil | Static hard iron is calibratable, but minimise it |
| H10 | Carrier honours the **`QUIET` line**: no BLE TX, backlight fixed, laser off, converters at fixed load | Pulsed currents are *not* calibratable |
| H11 | Tripod boss (if fitted) **at the rear**, brass or direct-in-aluminium, **never a steel insert** | And note the tripod's own screw is usually steel — a *variable* source |
| H12 | Module **bonded or captive** after calibration, not removable | Calibration is assembly-specific |
| H13 | **FFC strain-relieved at the AHRS end** (adhesive dab or chassis clamp) and **routed rearward only** | Residual cable tension pulls on the bonded board; the cable carries the 5 V supply current and must never cross the coil zone |
| H14 | **Screw head, washer or standoff at the four board holes no larger than 5.0 mm across**; insulating (nylon) washer advised. Holes are 2.1 mm NPTH for M2 | The closest copper that is not ground is 2.60 mm from the centre of H2 (`5V_FFC`, B.Cu), 2.78 mm from H3 (`+3.3VA`, F.Cu) and H4 (`5V_FFC` via); nothing within 3.2 mm of H1 (measured 2026-12-21, after `FFC_QUIET` and `FFC_EN` were routed away from H2; at H2 the `EN` track on F.Cu is at the same 2.60 mm since the power corner was re-laid out on 2026-12-22). 5.0 mm leaves at least 0.1 mm, to copper under solder mask. The closest pad that is not ground, so copper without mask, is 3.24 mm from the centre of H2 (U12 pin 1, `5V_OR`), then C61 at 3.29 mm: 0.74 mm beyond a 5.0 mm washer. Nothing larger |
| H15 | **Clear height above the component face greater than 6.35 mm at the three Sen-Z coils** (L1, L4, L7), with the margin set on the housing drawing. Nothing is mounted on the back | The Sen-Z-f is the tallest part (6.35 mm, PNI). Its bodies cover x 126.8–129.7, y 46.6–50.4 (L1), x 151.8–154.7, y 46.6–50.4 (L4) and x 139.3–142.2, y 78.1–81.9 (L7). The footprints carry no 3D model, so a 3D view of the board does not show it |
| H16 | **Support hole H5 at (140.0, 61.5), 2.1 mm NPTH, between triads A and B: plastic only.** A nylon or PEEK M2 screw, or a plastic pin, into a plastic boss; no metal screw, insert, washer or boss, brass included. It supports the board, it does not clamp it: fitted before calibration, never touched after | Added 2026-12-22: the four mounting holes are at y = 100 and y = 144, so the 60 mm of board that carries the magnetometers is held by the bond alone. The hole is 12.9 mm from the nearest coil bodies (L6 and L8; 15 mm or more from the others), against 19 mm for the nearest dowel: at that distance a metal fastener is a hard-iron source, and one that changes when re-torqued. No copper other than the planes within 7.3 mm; the planes stand 0.75 mm off the hole |

### H1 — the eddy-current problem

The RM3100 is magneto-**inductive**: it measures LC oscillation frequency, which depends
on coil inductance. A nearby conductor loads the coil through eddy currents and shifts
that inductance, i.e. **shifts the gain**. Skin depth in aluminium at ~100 kHz is
~0.26 mm, so a 2 mm wall is many skin depths and couples well. Worse, aluminium
conductivity varies ~0.4%/°C, so a fixed geometry becomes a **temperature-dependent gain
drift** — the class of error calibration handles worst.

### Status: downgraded to low risk — PNI is silent on non-ferrous metal

Checked against the **RM3100 & RM2100 Sensor Suite User Manual, Doc 1017252 R07**,
section 4.2.2 *Local Magnetic Field Considerations*. PNI lists only three hazards:

> large electric currents, large masses of **ferrous** material, or devices incorporating
> permanent magnets, such as speakers and electric motors

**Nothing about eddy currents or non-ferrous conductors.** A keyword search of the whole
manual for *eddy / aluminium / conductive / metal / enclosure / housing / mount* returns
nothing relevant.

That is weak but real evidence against the concern: the RM3100 ships in drone compasses,
marine and space applications, which routinely sit inside aluminium and CFRP structures.
PNI would very likely document it if aluminium proximity shifted gain materially.

**Revised position:**
- The hybrid housing (non-conductive nose) remains the **preferred** design — it is cheap
  insurance and the nose is a non-structural cover either way.
- But it is **no longer a blocker.** A one-piece aluminium chassis is an acceptable risk
  if it simplifies manufacture, provided H1 is tested at Rev A bring-up.
- Keeping ≥10 mm aluminium clearance remains sensible regardless.

PNI also documents the exact test method, should you want the number (manual §4.2.2):
place the eval board on a firm surface, gradually bring the component toward it, and note
when the field starts to change — holding board orientation constant throughout. Without
an eval board, bring the component toward one coil and watch the MagI2C reading.

### Related findings from the same manual

| Finding | Consequence |
|---|---|
| *"Position the sensor coils as close to each other as possible"* to minimise gradient error | **Within** a triad, group the three coils tightly. Separating the three *triads* for gradiometry is consistent with this — each triad still samples one clean field point |
| *"Keep capacitors, especially tantalum capacitors, far away from the sensor coils"* | **Corrects earlier guidance in this repo.** Decouple at the MagI2C, not at the coils |
| MagI2C within 10 cm of its coils; the two ASIC→coil traces as close together as possible | Trace-pair routing requirement |
| **AVDD may be switched off between measurements**; registers retained on DVDD | Per-triad AVDD gating gives power saving, time-multiplexing and de-energised idle coils in one mechanism |
| DVDD on whenever AVDD is on; DVDD first or simultaneous; AVDD within 0.1 V of DVDD | **Power-sequencing requirement** — needs a load switch or sequencer per MagI2C |
| AVSS/DVSS within 0.1 V; may share a plane if clean | Single ground plane is acceptable |
| Linear regime **±200 µT** (Earth ~50 µT) | 4× headroom |
| Sen-Z-f **polarity indicator is critical**; Sen-XY-f is insensitive to it | Footprint and placement care |
| Sen-Z-f **may be bottom-mounted** with ZDRVN/ZDRVP swapped | Option for managing its 6.35 mm height |
| **Halide-free solder paste required** for the coils, reflow *and* cleaning | Tell the assembler — easy to miss, and non-negotiable |
| Do **not** solder the MagI2C's exposed centre die pad | Footprint detail. The footprint has no land there, but six vias sit under that pad on each triad: see "Vias under the MagI2C die pad" in [Manufacturing at JLCPCB](#manufacturing-at-jlcpcb) |
| MSL: Sen-XY-f / Sen-Z-f level 1, MagI2C MLF level 3 | Handling and bake-out |
| 5 mil stencil, paste area much smaller than pad, to reduce tilt and misalignment | The SEN-Z tilt mitigation, confirmed |
| Reflow per J-STD-020, peak <260 °C; opposite side may be wave-soldered afterwards | Process window |

### The housing requirement, corrected

An earlier version of this section argued from θ ≈ 2δ/L that a printed housing "caps you
at ~0.25°". **That argument was inconsistent with H12.** The 2δ/L analysis describes a
*removable* board relocated by dowels. With the board **bonded and non-removable** (H12)
and the sensor→sight-axis transform **calibrated** against a known azimuth (surveyed
baseline or solar sighting), dowel clearance is irrelevant — the board sits wherever it
sits, calibration measures that, and only *subsequent movement* matters.

So the real requirement is **dimensional stability**, not locating precision:

| Property | Machined aluminium | POM / PEEK | Printed polymer |
|---|---|---|---|
| CTE | **~23 ppm/°C** | ~100 ppm/°C | 50–100+ ppm/°C, anisotropic |
| Creep / moisture uptake | negligible | low | **significant** — SLA creeps, FDM absorbs water |
| Thermal mass, gradient spreading | **high** | low | low |

Uniform expansion over a 20 °C transient is a *scale* change and harmless; what hurts is
*asymmetric* movement, which polymers do and aluminium essentially does not. Aluminium
also spreads thermal gradients across the accelerometers — directly attacking the
budget's largest term. **Machined aluminium remains the recommendation**, but on
stability and thermal grounds, not the 2δ/L number.

**Two acceptable paths — and JLCPCB fabrication decides between them:**

1. **Machined chassis + precision dowels** — precision *and* stability. **Not available as
   drawn with JLCPCB-drilled holes**: hole position tolerance is ±0.075 mm and NPTH
   diameter ±0.05–0.08 mm, so the board-side holes alone give δ ≈ 0.1 mm radial and
   θ ≈ 0.22° at the 52.2 mm dowel span. To use this path the PCB holes must be **drilled undersize at
   fab and match-drilled or reamed in the housing fixture** after assembly. Extra process;
   only worth it if the module must be removable.
2. **Stable housing + bonded board + calibrated transform** — **the default with JLCPCB.**
   Precision comes from calibration; the housing need only not move. The chassis dowels
   become assembly aids, not locators. A printed housing is *possible* on this path if
   stability is demonstrated over temperature and humidity; that demonstration is real
   work, and polymers make it harder. Machined aluminium is still recommended for
   stability and thermal mass.

**Where 2δ/L still applies:** if the module is ever **removed and refitted** (service,
carrier swap), dowel precision sets the repeatability — and H12 says recalibrate anyway.

| Fit | δ (radial) | θ at L = 52.2 mm |
|---|---|---|
| Reamed + ground dowel (H7/h6) | 0.006 mm | 0.013° |
| Machined, loose | 0.02 mm | 0.044° |
| Printed hole | ~0.15 mm | 0.33° |

### Assumed zoning

```
  0        30   40                95        135              175 mm
  ├─────────┤   ├──────────────────┤─────────┤────────────────┤
  │ LASER   │gap│  MAGNETOMETERS   │  AHRS   │ CARRIER + BATT │
  │         │   │  (POM/PEEK nose) │ (alu)   │  (alu)         │
  └─────────┴───┴──────────────────┴─────────┴────────────────┘
```

Self-contained handheld, ~175 × 48 × 28 mm, est. 200–250 g. Longer than the Cavway X1's
131 mm because **separating the coils from the battery is the dominant constraint** and
length is cheap. Coil-to-battery ≈ 100 mm.

Keep the laser **inline**, not offset: an offset creates parallax error scaling inversely
with shot distance — 20 mm offset on a 2 m shot is 0.57°. Correctable using the measured
distance, but inline avoids the complexity.

---

## Manufacturing at JLCPCB

The board is drawn by hand and fabricated **and assembled** at JLCPCB. These are the fab's
constraints treated as design inputs, verified Nov 2026 — recheck the live quote tool at
order time; they move.

### Decisions this forces

| Item | JLCPCB reality | Consequence |
|---|---|---|
| **Surface finish** | 6-layer: **OSP or ENIG only**. No HASL (planarity), no immersion silver | **OSP.** Non-metallic, flattest for the 0.4 mm MLF, no surcharge. Order fab + assembly together (OSP shelf life ~6 months, bare copper on rework) |
| **Stackup** | **JLC06161H-3313**: 35 µm outer, **15.2 µm (0.5 oz) inner**; 3313 0.099 / core 0.55 / **2116 0.109** / core 0.55 / 3313 0.099 mm | In2/In3 (L3/L4) sit across the 0.109 mm 2116 — the tight plane pair survives. Inner copper is 0.5 oz, not 1 oz |
| **Assembly tier** | Economic honours no process requests; 6-layer + fine pitch + special paste + consignment | **Standard PCBA** |
| **Datum** | Hole position ±0.075 mm; NPTH ±0.05–0.08 mm | PCB holes cannot be precision locators → **bond + calibrate** (housing path 2). See [H2](#housing-and-system-requirements) |
| **Edge clearance** | Component body ≥ **2.5 mm** from board edge | Met as placed (checked on the body outlines in the board file, 2026-12-22: the smallest distance is 2.50 mm, C49 and C52). A–B is 25.0 mm |
| **Vias under the MagI2C** | The 6-layer order form (seen 2026-12-22) offers "Epoxy Filled & Capped" (preselected), "Epoxy Filled & Untented" and "Copper paste Filled & Capped"; "Tented" and "Plugged" are greyed out. The form says vias over 0.5 mm in diameter are left unfilled, and the capabilities page gives 0.15 to 0.55 mm. Read as the **hole**: 0.15 mm is JLCPCB's smallest hole, while its smallest via pad is 0.25 mm, so a range starting at 0.15 cannot be the pad. The board's vias are 0.3 mm holes in 0.6 mm pads, inside the range on that reading. It is an inference, not JLCPCB's statement: **confirm it at the order review**. If it is the pad, the fallback is 0.5 / 0.3 mm vias (0.1 mm annular ring, within the rules) | **Select "Epoxy Filled & Capped" and write in the order remarks that the vias under U2, U4 and U6 are to be filled and capped** (or at least plugged) with solder mask over them, and check the confirmation. See [below](#vias-under-the-magi2c-die-pad--fabrication-requirement) |
| **Fiducials and panel** | Single boards under 70 × 70 mm are assembled on rails or in a panel (as read on JLCPCB's pages on 2026-12-22, not confirmed with them); the board is 40 × 110 mm | Three 1 mm fiducials with a 2 mm mask opening, FID1–FID3, at (157.0, 47.5), (123.0, 147.0) and (156.25, 147.5), added 2026-12-22. Order with rails or as a panel |
| **Footprint density** | IPC-7351B **medium or low** only | Courtyards accordingly; PNI's reduced-paste apertures go on the paste layer in your footprints |

### Vias under the MagI2C die pad — fabrication requirement

Recorded 2026-12-21, after the third review. Each MagI2C (U2, U4, U6) has six 0.6 / 0.3 mm
vias inside the shadow of its 2.5 × 2.5 mm exposed die pad. Relative to the part centre,
in board coordinates: GND at (−1.15, 0.5), (−0.45, 1.0), (0.9, 0.95) and (1.1, −0.4);
`+3V3` at (−1.0, −1.0); `CS_MAGn` at (0.3, 0.2). The same six on all three parts, read
from the board file.

The footprint has no land for the die pad, as PNI asks (Doc 1017252 V16.0: *"PNI
recommends not soldering to the exposed die pad in the center of the ASIC"*). The package
standoff is 0.035 +0.015 / −0.035 mm, so it can be zero: only solder mask separates the
`+3V3` and `CS_MAGn` via rings from the die pad.

**Decision: the layout stays.** The vias cannot leave the shadow: there is no room
between it and the inner ends of the pads, and they are the escape of the inner side of
the package.

**Requirement on the fabrication order:** these vias are to be **filled and capped**
(epoxy filled and capped, or at least plugged), **with solder mask over them**. Never
open, and not merely tented. State it in the order and check the fab's confirmation.

It remains a bring-up risk: a short there would show as a triad that does not answer, or
as a fault on `+3V3`.

### Design rules (6-layer)

| Rule | JLCPCB | Use |
|---|---|---|
| Min trace / space | 0.09 mm | 0.15 mm |
| Via drill / diameter | 0.15 / 0.25 mm | 0.3 / 0.6 mm — all 261 vias on the board |
| Drill size tolerance | +0.13 / −0.08 mm | — |
| Hole position tolerance | ±0.075 mm | drives the datum decision |
| SMD pad-to-pad (different nets) | 0.15 mm | — |
| Via / NPTH to track | 0.2 mm | — |
| Annular ring | via 0.05 (0.075 rec.), other 0.13, PTH 0.3 mm | — |
| Outline | ±0.1 mm precision / ±0.2 regular | request precision |

### KiCad Board Setup — values to enter

Ready for transcription into **Board Setup** (or a Konnect `set_design_rules` /
stackup call). Do this in the project the board is actually drawn in — board setup lives in
the `.kicad_pcb`/`.kicad_pro`, so a fresh project does not inherit it.

**Design Rules → Constraints** (KiCad's defaults are `0.0`)

| Field | Value | Note |
|---|---|---|
| Minimum clearance | **0.15 mm** | JLCPCB 0.09; netclass 0.2 still governs normal routing |
| Minimum track width | **0.15 mm** | JLCPCB 0.09 |
| Minimum via diameter | **0.45 mm** | JLCPCB 0.25 |
| Minimum via hole | **0.3 mm** | JLCPCB 0.15, but ≤0.25 mm drills carry a surcharge |
| Minimum annular width | 0.075 mm | JLCPCB via 0.05 min / 0.075 rec. |
| Minimum through hole | 0.3 mm | keep |
| Copper to hole clearance | 0.25 mm | keep |
| Copper to edge clearance | 0.5 mm | raised from 0.25 mm on 2026-12-21; it is what bounds the plane zones, drawn past the outline |
| Hole to hole clearance | 0.25 mm | keep — but **check PTH-to-PTH ≥ 0.45 mm by eye**; KiCad has one field, JLCPCB has two limits (via 0.2, PTH pad 0.45) |

**Net Classes** — as defined in `attinav.kicad_pro` on 2026-12-20, all JLCPCB-safe

| Class | Clearance | Track | Via dia / drill | Nets |
|---|---|---|---|---|
| Default | 0.2 | 0.25 | 0.6 / 0.3 | everything not matched below: 65 nets, the supplies included |
| MagFine | 0.15 | 0.15 | 0.6 / 0.3 | 64 nets, assigned by name pattern: every MagI2C pin net (`Net-(U2-*`, `Net-(U4-*`, `Net-(U6-*`), the Sen-Z polarity nets, `/SPI_*`, `/CS_MAG*`, `/DRDY_MAG*`, `/AVDD_EN*`, `/TEMP_MAG*`, `/MAG*/AVDD_SW`, and on the accelerometer side `/ACC_SCLK`, `/ACC_MISO`, `/ACC_MOSI`, `/CS_ACC1`, `/CS_ACC2`, `/CS_IMU`, `/IMU_INT` |
| Power | 0.2 | 0.7 | 1.0 / 0.5 | **none** — no net is assigned to the class |

The netclass track width is only the default the router starts from; the floor is the
0.15 mm board constraint above. As routed, MagFine nets are 0.15 mm but for three 0.2 mm segments; Default nets are
drawn at 0.15 to 0.3 mm. Over the whole board, counted on 2026-12-22: 1077 segments at
0.15 mm, 82 at 0.2 mm, 48 at 0.25 mm and 344 at 0.3 mm. No
track is 0.7 mm wide: `+3V3` and `GND` are carried by the planes, and no supply uses the
Power class. `attinav.kicad_dru` lowers the clearance to 0.15 mm between the pads of the
0.4 mm-pitch packages (U2, U4, U6, U10) and for tracks at the MagI2C pads.

**`+3.3VA` as routed.** The analog rail has no plane. It is a single track tree on F.Cu
and B.Cu, 0.2–0.3 mm wide, that starts at R28 (pad 2) with the 22 µF and 100 nF of the RC
split (C26, C27) and test pad TP8. Close to R28 it forks:

- one branch, 14 mm long, to the MCU's VDDA pin (U9 pin 13) and its decouplers C40, C41;
- the other is a daisy chain to the accelerometers: C49 and U14 VDD (21 mm of track from
  R28), C50 and U14 DVIO (42 mm), C46 and U13 DVIO (65 mm), then under U13 on B.Cu to C45
  and U13 VDD (78 mm).

The load is small: 1.2 mA typical per SCA3300 (Doc 3165 Rev 3, Table 1) and the ADC's
draw on VDDA while it converts, 0.13 mA at 10 ksps and up to about 1 mA at the highest
rate (DS13737 Rev 10, typical, 14 bit single-ended). That is 2.4 to 3.4 mA, and 11 to
16 mV across the 4.7 Ω of R28. The VREF+ pin current is not included. Earlier versions
of this file said "~60 mV at ~12 mA"; nothing on the net draws 12 mA.

So U13 is supplied through U14's decoupling nodes, at the end of 78 mm of track. The
lengths were re-traced on 2026-12-21 after the accelerometer pads moved; the earlier
figures (16, 23, 51, 69, 82 mm) came from a trace that missed junctions and took the long
way round. Lengths
are path lengths traced on the board file, not a resistance or noise measurement.

**Physical Stackup** — 6 copper layers, 1.6 mm, **JLC06161H-3313**

| Layer | Type | Material | Thickness | Note |
|---|---|---|---|---|
| F.Cu | copper | — | **0.035** | 1 oz |
| — | prepreg | **3313**, εr 4.1 | **0.0994** | was 0.1 |
| In1.Cu | copper | — | **0.0152** | **0.5 oz** — was 0.035 |
| — | core | FR4 | **0.55** | was 0.535 |
| In2.Cu | copper | — | **0.0152** | 0.5 oz |
| — | prepreg | **2116** | **0.1088** | the In2/In3 plane pair gap; was 0.1 |
| In3.Cu | copper | — | **0.0152** | 0.5 oz |
| — | core | FR4 | **0.55** | |
| In4.Cu | copper | — | **0.0152** | 0.5 oz |
| — | prepreg | **3313**, εr 4.1 | **0.0994** | |
| B.Cu | copper | — | **0.035** | 1 oz |

Sums to ~1.54 mm copper + dielectric, ~1.56 mm with mask — JLCPCB's "1.6 mm" nominal.

**Copper finish: `OSP`** (KiCad's dropdown has it; the default is `None`). Solder mask colour
and silkscreen as you like — neither is magnetically relevant.

### Part sourcing status

| Part | JLCPCB / LCSC | Status (Nov 2026) | Action |
|---|---|---|---|
Stock moves: the status column says what was seen when the row was written, without
counts. Check the live listing at order time.

| Part | JLCPCB / LCSC | Status | Action |
|---|---|---|---|
| **RM3100** (coils + MagI2C) | LCSC C464558 | Listed (Nov 2026), but the listing does not say whether one unit is the ASIC alone or the full set, and the part is not in the JLCPCB assembly library. Odd-form 6.35 mm solenoid risks *"large and difficult to process"* rejection | **Consign** (decided 2026-12-20) |
| **SCA3300-D01-1** | JLCPCB C2655105 | Stocked, Extended, SMT (Nov and Dec 2026). *"PCB assembly fixture needed to protect and support this part"* | Order through JLCPCB; expect a fixture charge |
| **MCU — STM32U575RGT6** (decided 2026-11-01) | **LCSC C5270980** | Non-Q LQFP-64, 1 MB flash, 784 KB RAM; stocked, JLCPCB Extended part (Nov and Dec 2026; the quantity changed a lot between the two looks). Pin-identical to U585RIT6 (U585 = U575 + crypto accelerators, not needed). U585RIT6 (C5271042) was out of stock at LCSC in Nov 2026 | U585RIT6 is a zero-change drop-in upgrade. No MCU consignment. Verify the listing is ST-branded, not the GD32F527 "similar" part |
| **ICM-42688-P** | **LCSC C1850418** (genuine TDK InvenSense) | Stocked, Extended (Dec 2026). Corrects the Nov 2026 entry, which named C54308212 — a Tokmas clone — as the only option | Order the genuine part through JLCPCB; no consignment needed |
| **SCH16T-K20** | not at LCSC / JLCPCB | Only the K01 and K10 variants are listed there. Ordering code `SCH16T-K20-1` and its packing suffix to be confirmed with a distributor | **Consign** |
| **TPS7A2033PDBVR** | LCSC C2862740 | Stocked, Extended part | Order; accept the loading fee |
| **FFC connector, Molex 200528-0080** | LCSC C6074066 | Extended part, bottom contact | Order |
| Pt1000, non-magnetic passives | — | See [Sourcing](#sourcing--bom-state-2026-12-20) | — |

### Sourcing — BOM state, 2026-12-20

Every schematic symbol that stands for a part now carries `MPN`, `Manufacturer`, `LCSC`
and `Rating` fields (118 of 150 symbols; the other 32 are holes, solder jumpers, test pads
and the Tag-Connect pad pattern, which have no part). **The schematic fields are the
source of truth**; the scratch BOM they were prepared from is not kept, and differs from
them on purpose for D2 and R1/R9/R17. The fields were pushed to the footprints with
"Update PCB from Schematic" on 2026-12-21, which cleared the 118 schematic-parity warnings.
This section records the choices that are not obvious from the schematic, and what is
still open.
Distances are measured on the board file, pad copper to the nearest coil body.

**Open — parts inside the "~10 mm from a coil" rule with nickel terminations.** The rule
(Phase 2, and README "Architecture") asks for non-magnetic capacitors within ~10 mm
of a coil. As placed, eight capacitors are inside it; seven still carry nickel (C1 became
a non-magnetic part on 2026-12-21, see the table), and two load switches sit inside the
same radius. Their nickel is static hard iron, fixed
to the board and absorbed by calibration, so this is a deviation from the stated rule and
not a known error source; it stays open until the parts are moved, replaced, or the rule
is reworded.

| Parts | Value | Distance | State |
|---|---|---|---|
| C3, C4, C9, C10, C15, C16 | 100 nF 0402 | 9.1–9.2 mm | No non-magnetic 100 nF was found in 0402. Standard part kept (Samsung CL05B104KO5NNNC). Option: change the footprint to 0603 and fit Knowles 060330160104JXT (LCSC C2170606) |
| C12 | 10 µF 0603 | 8.5 mm from L8 | No non-magnetic 10 µF was found in any small case. Standard part kept. C6 and C18, which do the same job on the other two triads, are beyond 10 mm. **Largest on-board magnetic term:** a 10 µF X7R part has nickel inner electrodes, not only a nickel barrier, so C12, and C6 and C18 a little further out (12.55, 12.67 and 17.53 mm centre to centre from the nearest coil), carry more nickel than all the 0402 parts together. The eighth review (2026-12-22) estimated 60–120 nT at the coil for C12; it is an estimate, not a measurement. Static, fixed to the board and absorbed by the calibration as hard iron; only its change with temperature would remain. Not moved |
| C1 | 1 nF 0402 | 8.9 mm from L8 | **Closed 2026-12-21:** Knowles 040230500102JXT in the schematic (1 nF, 50 V, ±5 %, X7R, FlexiCap termination on a copper barrier with matte tin, μr = 1.0000 per Knowles' non-magnetic datasheet, issue 18). In distributor stock, not at LCSC: consigned or hand-fitted. C7 and C13 share C1's symbol and take the same part, although they are beyond 10 mm |
| U1, U3 | TPS22917DBVR load switch, SOT-23-6 | 9.7 mm from L8 (leads; the bodies are at 10.4 mm) | Lead-frame material and finish not checked, so they are counted with the nickel-terminated parts. No alternative looked for. Standard part kept. U5, the same part on triad C, is at 13.8 mm |

**Decided 2026-12-22 — resistors near the coils: standard parts on the first boards.**
The eighteen 121 Ω series resistors of the coil drive lines sit 3.8–7.9 mm from the
nearest coil body (six at 3.8 mm) and are standard thick-film parts with a nickel
barrier. The rule as written names only capacitors and the Pt1000; these resistors are
closer to the coils than any capacitor. Their field is fixed to the board and absorbed
by the calibration; what is not known is how much it changes with temperature, with
time or after exposure to a magnet. To measure on the first board: whether the
magnetometer offsets move with temperature more than the Pt1000 compensation explains,
and whether they shift after a magnet has been brought near. A non-magnetic part has
the same 0402 footprint, so it can be fitted at a later order or swapped by hand.
Searched again on 2026-12-22, no stocked 121 Ω non-magnetic 0402 found: Vishay
PNM0402E1210BST1 is a valid code in the PNM datasheet (Doc 60057) but has no distributor
listing (the 10 kΩ of the same series is stocked); Susumu's NRG series (non-magnetic
thin film, new in 2026, 1005 size, 10 Ω to 1 MΩ) has no 121 Ω at Mouser, only 120 and
130 Ω. NRG1005P-121-B-T5 is the 120 Ω part (0.1 %, 25 ppm/°C; in Susumu's code "121"
is 12 × 10¹): not stocked, 20 weeks, minimum 10 000 pieces at 0.636 €, so 6360 € for
18 resistors a board. 120 Ω would do electrically: it lies inside the 119.8–122.2 Ω of
the 121 Ω ±1 % part, and PNI allows other bias resistors (Doc 1017252 V16.0, Table 3-1,
footnote 1). Neither series is at LCSC. To look at again if the first board shows a
drift: a distributor stocking the 120 Ω in small quantities, or samples from Susumu.

**Chosen.**

- **R1, R9, R17** (10 kΩ 0.1 %, Pt1000 dividers, 11 mm from a coil): Vishay
  PNM0402E1002BST1, non-magnetic termination, LCSC C2076169.
- **Pt1000 (TH1–TH3, 1.4 mm from a coil):** IST P1K0.0603.3FC.B.S flip chip, thin-film gold
  pads. Two things to settle before ordering: IST has to confirm that the pad stack is
  non-magnetic (the datasheet names no nickel layer but does not say "non-magnetic"), and
  the order code has to be the one taped sensor side down (154448). The question on the
  pad stack (layers, any nickel, iron or cobalt, a nickel-free variant) was sent to IST on
  2026-12-22; no answer yet. The land is settled
  since 2026-12-21: footprint `attinav:IST_FlipChip_0603_3FC`, two pads 0.45 × 0.70 mm
  centred at ±0.65 mm. IST's own land (DTPFC_E2.4.2: Z 1.45, G 0.85, X 0.70 mm) is two
  0.30 × 0.70 mm pads; the footprint keeps its gap and width and extends each pad 0.15 mm
  outwards, so that a joint can be seen and reworked by hand. The stock `R_0603` pads
  used until then were 0.80 × 0.95 mm, 3.6 times the area IST draws, which invites the
  chip to float or tilt in reflow. No silkscreen. The tracks were not touched: their
  ends fall inside the new pads.
  Not at LCSC: consigned or hand-fitted. Fallback with a nickel barrier, assembled by
  JLCPCB: LCSC C7427332.
- **RM3100 parts and the SCH16T-K20:** consigned.
- **D2:** yellow-green LED, KT-0603YG (LCSC C2289). A true-green LED with a forward voltage
  around 3.1 V barely lights through 1 kΩ from 3.3 V.
- **C28** on `+5V`: 10 µF X5R 25 V (Samsung CL10A106MA8NRNC), not the 10 V X7R used for the
  other 10 µF positions.
- **TVS D8 (on `VBUS`):** the Vishay SMF5V0A-E3-08, not the Littelfuse SMF5.0A. Both
  have the same voltages, but Vishay specifies 5 µA maximum leakage at 5 V where
  Littelfuse specifies 400 µA. Read in the `-E3` document on 2026-12-21 (Vishay Doc 85881
  Rev 2.4): breakdown 6.40–7.1 V at 10 mA, clamp 9.2 V at 21.7 A. It stays a 5 V part
  because `VBUS` also feeds U7 (USBLC6-2SC6), which conducts a little above 6 V.
- **TVS D6 (on `5V_FFC`): SMF12A-E3-08** since 2026-12-21 (LCSC C1972963, Extended).
  Stand-off 12 V, breakdown 13.3–14.7 V at 1 mA, clamp 19.9 V at 10.1 A (same document),
  below the 21 V the over-voltage switch U12 stands on its input. A 5 V TVS there would
  conduct continuously, and burn, on a carrier that delivers 9 or 12 V by mistake; the
  12 V part does not, and U12 simply stays open. The SMF13A clamps at 21.5 V, too high.
  The symbol is still the library's `Diode:SMF5V0A` with the value changed; same `D_SMF`
  footprint, compared with the package drawing on 2026-12-21.
- **Over-voltage switch U12: onsemi NCP360SNT1G** (TSOP-5, LCSC C603707, Extended),
  added 2026-12-21 between the Schottky OR node (`5V_OR`) and `+5V`. Read in NCP360/D
  Rev. 11: input 21 V maximum, over-voltage lockout 5.43 / 5.675 / 5.9 V with 100 mV
  hysteresis, under-voltage lockout 3.0 V, turn-off 0.8 µs typical and 1.5 µs maximum,
  turn-on 4 ms typical and 15 ms maximum, 105 mV typical and 200 mV maximum drop at
  500 mA, 24 µA typical and 35 µA maximum supply current, 1 µF required on IN and on OUT
  (C61, C62: 1 µF X7R 25 V 0603, Murata GRM188R71E105KA12D, LCSC C86020). `EN` (active
  low) is tied to ground, `FLAG` is left open: the MCU is not powered when the switch is
  open. The pass transistor has a body diode from OUT to IN, which is why the two
  Schottkys stay. The footprint is `Package_TO_SOT_SMD:SOT-23-5`, as for U8: KiCad's
  `TSOP-5_1.65x3.05mm_P0.95mm` has pads 0.51 mm long that leave no toe at the maximum
  lead span, and onsemi's own land (case 483) is 1.0 × 0.7 mm pads on rows 2.4 mm apart.
  **For the assembler:** the TVS symbol names its pins A1 and A2, not A and K, so nothing
  in the schematic says which end is the cathode. Pin 1 (A1) is on the 5 V input and
  pin 2 (A2) on ground, and pad 1 of the `D_SMF` footprint is the cathode end. Check the
  rotation of D6 and D8 in the pick-and-place file against the footprint's cathode mark at
  DFM.

**To fix at order time.**

- The `Datasheet` field of TH1–TH3 points at IST's flip-chip document since 2026-12-21.
- R41 (4.7 kΩ, UNI-ROYAL 0402WGF4701TCE): LCSC C25900 (Basic), entered 2026-12-21.
- **Debug cable for J1: order the Tag-Connect TC2030-CTX-NL.** The footprint on the board
  is the stock `Connector:Tag-Connect_TC2030-IDC-NL_2x03_P1.27mm_Vertical` (pads only, no
  part), but the pads are wired 1 `+3V3`, 2 `SWDIO`, 3 `NRST`, 4 `SWCLK`, 5 `GND`, 6 `SWO`
  (netlist, 2026-12-21), which is the pinout of the TC2030-CTX-NL cable (6 pads to a
  10-pin Cortex debug plug); the symbol's `Datasheet` field already points at the
  TC2030-CTX document. The plain TC2030-IDC-NL cable has the same footprint and another
  pin assignment at its far end, and needs an adapter.
- **FFC cable for J4: same-side or opposite-side contacts not decided.** The fourth
  review (2026-12-21) read Molex sales drawing 2005281000-SD rev C, sheet 4, section
  B-B: both contact points are on the lower beam and point up, so the part is bottom
  contact (the cable's conductors face the board), and the cable enters from the actuator
  side, opposite the solder tails. The drawing carries no pin-1 mark: the board's pad
  numbering defines pin 1. Which cable type the carrier needs depends on the connector at
  the other end and on that numbering; check it on the physical part before ordering the
  cable. See Phase 4, `interface.kicad_sch`.
- **C59 is a 0603 since 2026-12-21.** It decouples the SCH16T's 3.3 V pin 17, where Murata
  asks for 0.7 µF minimum (1 µF nominal, 1.3 µF maximum; Doc 11624 Rev 3, Table 81). The
  1 µF 0402 X7R 10 V first chosen (GRM155Z71A105KE01D) loses 27.8 % at 3.3 V in Murata's
  own characteristic data (typical, 1 kHz, 1 Vrms, 25 °C), which gives 0.63 µF with the
  −10 % tolerance and the 0–40 °C drift; no 1 µF 0402 in Murata's range has a real margin
  (the best, GRM155D71E105KE11, reaches 0.716 µF). C59 is now GRM188R71E105KA12D (1 µF,
  25 V, X7R, 0603, LCSC C86020): 0.82 to 1.01 µF at 3.3 V on the same computation. It sits
  at (134.75, 132.5), 0.25 mm west of the old position, to clear U11's courtyard.
  The same 0402 part stays on VREGD (C56, 1.5 V bias: 0.82 to 1.04 µF) and the 10 µF 0603
  on VREGA (C57, 2.5 V bias: at least 6.2 µF against 4.6 µF). These figures are at the
  maker's measuring level; at the millivolt level a decoupling capacitor really sees,
  Murata's impedance model gives lower values for every part, and the gyro datasheet does
  not say which reading it means. Ageing is not included.

### Consignment

Overseas parts ship to JLCPCB's **Hong Kong warehouse** under the compliant consignment
flow. Only parts with a JLC number (or engineer approval for a new part) can be consigned;
a consigned part number **cannot be mixed** with the JLCPCB-stocked same part in one order;
~**$45 customs handling** per parcel (<5000 CNY), duties on you; packaging instructions
appear in the order flow and are strict. Consigned parts are not tested. Budget one
consignment parcel per build covering the RM3100 sets, the SCH16T-K20, the Pt1000 flip
chips and any non-magnetic passive that JLCPCB does not stock.

### Solder paste

No halide-free option exists as a checkbox. **Standard PCBA**, state **ROL0 / halide-free
required for PNI coils** in the PCBA Remark, and open a ticket before production for
written confirmation. Their Type 4 lead-free no-clean paste is *probably* ROL0; do not
assume.

---

## Phase 2 — Parts

- [ ] **Order RM3100 parts.** Primary: [cavedevice.com](https://cavedevice.com/products/magnetometer-sensor-rm3100-set-by-pni)
      — €20/kit, individual parts from €4, **no MOQ**, EU shipping. Confirm stock first.
- [ ] **Check whether LCSC C464558 is available for JLCPCB assembly** — in the JLCPCB
      parts library or via the "pre-order" flow; the public part page is a JS shell and
      could not be read. If yes this is significant: it hands the SEN-Z placement-tilt risk
      to a professional pick-and-place. **Risk:** JLCPCB's T&Cs reject *"parts that are
      large and difficult to process"*, and a 6.35 mm solenoid is an odd-form part — expect
      hand placement or refusal. **Fallback:** consign the coils and ASICs (see
      [Manufacturing at JLCPCB](#manufacturing-at-jlcpcb)).
- [ ] Order for **3+ board builds**, not 1. Murata lead times are the schedule risk, and
      multiple units let you characterise part-to-part spread for the error budget.
- [ ] Source **non-magnetic MLCCs** (Cu/Ag termination) **only where a capacitor must sit
      within ~10 mm of a coil.** PNI's rule is to keep capacitors — tantalums especially —
      *away* from the coils, so decoupling belongs at the MagI2C. Standard MLCCs are fine
      there. **Still open (2026-12-21):** eight capacitors ended up 8.5–9.2 mm from a coil
      and no non-magnetic part was found for seven of them (the eighth, C1, has one); two load switches (U1, U3)
      are at 9.7 mm — see
      [Sourcing](#sourcing--bom-state-2026-12-20).
- [ ] Confirm the assembler can use **halide-free solder paste** — PNI requires it for the
      sensor coils, for both reflow and cleaning. Non-negotiable and easy to miss.
      **At JLCPCB there is no checkbox for this.** Their line uses Type 4 lead-free
      paste; standard no-clean is usually ROL0 (halide-free) but is not guaranteed. Route:
      **Standard PCBA tier only** (Economic honours no process requests), state the ROL0
      requirement in the **PCBA Remark** field, and open a support ticket before
      production to get written confirmation.
- [ ] **Pt1000 ×3 in a verified non-magnetic package.** SMD thin-film RTDs typically carry
      Ni-barrier terminations like MLCCs — the platinum element is clean, the package may
      not be. Leaded element or confirmed Cu/Ag terminations. **Part chosen 2026-12-20,
      not yet verified:** IST P1K0.0603.3FC.B.S flip chip — see
      [Sourcing](#sourcing--bom-state-2026-12-20).
- [ ] **TMP117: at most one**, as a board-level thermal-soak reference. The SCA3300's
      internal die sensor (18.9 LSB/°C, 0.053 °C) is the correct source for accelerometer
      compensation, so the two per-accel TMP117s are dropped.
- [x] **USB ESD protection and TVS on 5 V in** — previously missing. On the schematic as
      USBLC6-2SC6 on the data pair and a TVS on each 5 V input (SMF5V0A on `VBUS`,
      SMF12A on `5V_FFC`; the TPD4E05U06 idea was dropped with the USB-C receptacle),
      followed since 2026-12-21 by the over-voltage switch U12 (NCP360SNT1G).
- [ ] Source **non-magnetic M2 hardware** — brass, titanium or nylon.
- [ ] **Screen candidate hardware and materials with a smartphone magnetometer.** Any app
      exposing the raw sensor works; A/B against a known-non-magnetic reference rather
      than trusting absolute values, and work away from the phone's own MagSafe ring.
      Resolution is ~0.1–0.5 µT against a 35 nT budget, so it answers *"is this steel?"*
      and nothing finer — enough for dowels (H3), cells (H5) and tripod inserts (H11),
      but **not** for a single 0603's Ni barrier termination. Cannot resolve
      [H1](#h1--the-eddy-current-problem).
- [ ] Consider buying a **Cavway X1 as a reference instrument** (±0.4° / ±0.2°) for
      cross-checking. Note: never place two instruments side by side — they interfere
      magnetically. Shoot the same legs sequentially.

Alternative suppliers: Solsta UK (authorized, post-Brexit customs), PNI direct
(`sales@pnisensor.com`, $250/10 suites). **Avoid brokers** — counterfeit risk.

---

## Phase 3 — Library (highest-risk step)

With no prototype, footprint correctness is only proven after fab. Treat accordingly.

**Done 2026-11-01** — project library `attinav` (`components/attinav/`), registered in both
project tables. Only the physical-part check below remains.

| Part | Symbol | Footprint | Source / notes |
|---|---|---|---|
| Sen-XY-f | `attinav:RM3100_Sen-XY-f` | `attinav:PNI_Sen-XY-f` | UM Fig 3-3. **Lands at 5.80 c-c, paste at 5.30 c-c** — the 5.30 dimension is the *termination* pitch; lands sit 0.25 outward. Paste 0.60×1.20 on separate F.Paste-only pads |
| Sen-Z-f | `attinav:RM3100_Sen-Z-f` | `attinav:PNI_Sen-Z-f` | UM Fig 3-6. Lands 2.40×1.95, gap 0.40; paste 1.66×1.35 flush to the inner edge. **Pad 1 = polarity end; orient per UM Fig 4-4 (NED)** |
| MagI2C | `attinav:RM3100_MagI2C` (28 pins, Table 4-1) | `attinav:PNI_MagI2C_MLF-28_4x4mm_P0.4mm_NoEP` | Stock QFN-28 P0.4 lead geometry (0.25×0.825); EP omitted per UM Fig 3-7. Pin 1 top-left, CCW — matches PNI |
| SCA3300-D01 | `attinav:SCA3300-D01` (Table 6) | `attinav:Murata_SCA3300-D01` | Doc 3165 Rev 3 Fig 10 and Doc 2702 Rev 5 Fig 6: lands 0.61×0.98, pitch 1.0, **7.87 over the outer edges of the two rows** (row centres 6.89 apart). **Corrected 2026-12-21:** the footprint had the row *centres* 7.87 apart, see below |
| ICM-42688-P | `attinav:ICM-42688-P` (DS v1.9 Table 10) | **stock** `Package_LGA:LGA-14_3x2.5mm_P0.5mm_LayoutBorder3x4y` | 4-3-4-3 CCW matches TDK D1=1.5 / E1=1.0; no centre pad (TDK: must not be soldered). **Verify the pin-1 corner against DS Fig 5 at placement** |
| Pt1000 | **stock** `Sensor_Temperature:PT1000` | `attinav:IST_FlipChip_0603_3FC`, from IST's land drawing | — |
| STM32U575RGT6 (U585RIT6 drop-in), TPS7A20, TMP117 | stock `MCU_ST_STM32U5:STM32U575RGTx` (same pinout as `STM32U585RITx`), `TPS7A20xxxDBV`, `TMP117xxDRV` | stock LQFP-64, SOT-23-5, WSON-6 1.5×1.5 | verified present in the installed libraries |

Checked three ways: Konnect readback of pads and pins, `kicad-cli fp/sym export` (KiCad's own
parser accepts every file), and rendered inspection of all four footprints. **These checks
show that a footprint is what was typed in, not that what was typed in matches the
part.** The SCA3300 footprint passed all three and was wrong until 2026-12-21: Murata's
7.87 mm is the distance between the outer edges of the two pad rows (Doc 3165 Rev 3,
Figure 10), and it had been entered as the distance between the row centres, which left
each 0.78 mm lead only 0.355 mm on its pad. The third review found it by reading
Figure 10 against Doc 2702 Rev 5 (section 5.1, Figure 6: lead 0.50 × 0.78, land
0.61 × 0.98, 0.06 inward and 0.14 outward of the lead) and Figure 9 (7.60 ± 0.1 over the
lead tips). Pad centres are now at ±3.445 mm. U13 and U14 were refreshed from the
library and 21 short track segments extend the existing stubs to the moved pads (the old
stub no longer reached U13 pad 7, `ACC_MOSI`).

**Compared with the package drawings, 2026-12-21.** After that error the fourth review,
a pass independent of the people and scripts that drew the footprints, compared every
footprint on the board numerically with the drawing of its part, and found no
dimension error:

| Footprint | Compared with |
|---|---|
| `attinav:Murata_SCA3300-D01` (U13, U14) | Murata Doc 3165 Rev 3, Figure 10, and Doc 2702 Rev 5 |
| `attinav:Murata_SCH16T_SOIC-24` (U11) | Murata Doc 11624 Rev 3 (the K01 drawing) |
| `attinav:PNI_MagI2C_MLF-28_4x4mm_P0.4mm_NoEP`, `PNI_Sen-XY-f`, `PNI_Sen-Z-f` | PNI Doc 1017252 |
| `LGA-14_3x2.5mm_P0.5mm` (ICM-42688-P, U10) | TDK DS-000347 Rev 1.6 |
| `LQFP-64_10x10mm_P0.5mm` (U9) | ST DS13737 Rev 10 |
| `SOT-23-6` (TPS22917 U1, U3, U5; USBLC6-2) | TI SLVSDW8B; ST DS4260 Rev 7 |
| `SOT-23-5` (TPS7A20, U8) | TI SBVS338H |
| `D_SOD-123F` (PMEG2010AEH) | Nexperia data sheet of 8 October 2024 |
| `D_SMF` (D6, D8) | Vishay Doc 86330 Rev 1.1 (`-M` series; the part ordered is `-E3`, same DO-219AB package) |
| `Molex_200528-0080` (J4) | Molex sales drawing 2005281000-SD rev C |
| `JST_SH_SM04B-SRSS-TB` | JST drawing of the part |
| `Tag-Connect_TC2030-IDC-NL` (J1) | Tag-Connect TC2030 drawing |

Not compared: the LED land (`LED_0603`, KT-0603YG), the chip passives (stock KiCad 0402,
0603 and 0805 lands). The Pt1000 land was drawn from IST's document on 2026-12-21 (Sourcing). One
difference was noted and left: the solder-mask expansion is 0 on the board
(`pad_to_mask_clearance 0`, no pad carries its own margin), where PNI draws 0.125 mm per
side around the coil lands; the fabricator's default expansion applies. This comparison
is with drawings. The check with the parts in hand, at the end of this phase, is still
owed. Courtyards came
out pad-derived from `create_footprint` (SCA3300 was **1.5 mm short per side**) and were
corrected to body-or-pads + 0.25. Known cosmetic: silk boxes on Sen-Z-f / SCA3300 follow
the pad envelope, not the body; MagI2C symbol side pins read bottom-up.

Konnect's library search covers only the project libraries — the stock KiCad
libs are not in the global table it reads. Harmless in the GUI; matters for Konnect-driven
placement later.

- [x] SEN-XY symbol + footprint (PN 13104)
- [x] **SEN-Z symbol + footprint (PN 13101) — precision-critical.** Pad, paste and mask
      geometry straight from the PNI manual: 5 mil stencil, paste area much smaller than
      pad. Coil tilt → axis misalignment → azimuth error.
- [x] MagI2C symbol + footprint (PN 13156, 28-pin MLF 4×4)
- [x] SCA3300-D01 symbol + footprint (12-pin pre-molded, 8.6 × 7.6 × 3.3 mm)
- [x] Pt1000 symbol — footprint per the chosen **non-magnetic package** (leaded or verified
      Cu/Ag terminations), not a generic 0603
- [x] Verify the chosen STM32U585 variant in `MCU_ST_STM32U5` (see the stock note in
      Phase 4); check ICM-42688-P, the ESD array and TVS; TMP117 only if the single
      board-reference unit is kept
- [ ] **Verify every footprint against the physical parts in hand** before releasing
      gerbers — 1:1 paper printouts, parts laid on top, calipers on the MLF. This is the
      step a prototype would have caught for you.

---

## Phase 4 — Schematic

- [x] **Go hierarchical.** Root `attinav.kicad_sch`
      (A4) now only holds sheet instances; all circuitry lives in child sheets.
- [x] Sheets: **power**, **MCU**, **magnetometer (instantiated 3×)**, **accel**,
      **interface** — all done 2026-11-01.
  - [x] **`accel.kicad_sch`** — 2× SCA3300-D01 on SPI2 (`CS_ACC1`, `CS_ACC2`), each with
        the four 100 nF of Murata DS Fig. 15 (VDD, A_EXTC, D_EXTC, DVIO), RESERVED/AVSS/
        DVSS/EMC_GND to GND. **VDD and DVIO both on `+3.3VA`**: Murata requires DVIO never
        above VDD, and `+3V3` sits 11–16 mV above `+3.3VA` (drop across R28 at 2.4–3.4 mA,
        see "`+3.3VA` as routed") — tying DVIO to `+3V3`
        would violate that permanently. ICM-42688-P on SPI2 (`CS_IMU`, `IMU_INT` on INT1),
        VDD/VDDIO on `+3V3` with 100 nF + 2.2 µF / 10 nF (TDK DS Table 11), RESV and FSYNC
        to GND. **Layout rule recorded on the sheet:** ACC2 rotated 90° about Z from ACC1,
        sight axis on X/Y.
  - [x] **SCH16T-K20 gyro (U11) on the accel sheet, 2026-12.** On SPI2 with the
        accelerometers and the IMU (the MCU has no free SPI bus): `CS_GYRO`, `GYRO_RST`
        (EXTRESN), `GYRO_DRY` (DRY_SYNC). Fed from `+3V3`: 41 mA through the 4.7 Ω RC split
        of `+3.3VA` would drop 0.2 V. No load switch — an unpowered part would clamp the
        shared bus — so it stays powered and is **held in reset by the firmware**
        (`GYRO_RST` low, `CS_GYRO` high): the part is populated but not used, there is no
        driver for it. Capacitors per Murata
        Doc 11624 Table 81: 1 µF on VREGD and on V3P3 pin 17, 10 µF on VREGA, 100 nF on
        V3P3 pin 8 and on VDDIO; TA8/TA9 to GND, pin 2 floating. The K20 is pin-identical
        to the K01 (Doc 12898 Rev 2 against Doc 11624 Rev 6). Symbol `attinav:SCH16T-K20`,
        footprint `attinav:Murata_SCH16T_SOIC-24` (Doc 11624 land pattern). Neither
        `CS_GYRO` nor `GYRO_RST` has a pull resistor: the firmware must hold CS high and
        drive reset from boot, and must not pull or drive `GYRO_DRY` while unused.
        **"Held in reset" is therefore true only while the firmware runs.** While the MCU
        is in reset, or in the ROM bootloader (which makes PB8 the FDCAN1 receive pin,
        AN2606 Rev 71 Table 230), the SCH16T's own pull-up releases EXTRESN and the gyro
        is out of reset; Murata gives 10 mA max for its low-power mode (Doc 12898 Rev 2
        Table 2) and specifies no current for EXTRESN held low. `CS_GYRO` then rests on
        the SCH16T's internal pull-up (60–140 kΩ strong, 200–400 kΩ weak, Doc 12898 Rev 2
        Tables 10 and 11).
  - [x] ~~**Open from the accel sheet:** the `attinav:SCA3300-D01` symbol types MISO
        (pin 6) as *Output*, so two parts on SPI2 raise ERC "Output connected to
        Output".~~ Closed: ERC no longer reports it (checked 2026-12-21). Still expected
        and benign: ICM FSYNC (U10 pin 9, bidirectional) tied to GND warns against the GND
        `PWR_FLAG`. Since 2026-12-21 a second warning of the same kind stands beside it:
        PB5 (U9 pin 57, bidirectional) tied to GND, see the MCU pin table.
  - [x] **`interface.kicad_sch`** — 8-pin 1.0 mm FFC, J4 = Molex 200528-0080 (Easy-On,
        right-angle, bottom contact, 8 circuits; LCSC C6074066), footprint
        `Connector_FFC-FPC:Molex_200528-0080_1x08-1MP_P1.00mm_Horizontal`. As placed
        (2026-12-20) the contact tails are inboard (pads 1–8 at y = 142.34) and the body
        runs to y = 147.44, 2.56 mm from the rear edge, so the cable leaves rearward. **Read
        from the Molex drawing on 2026-12-21** (sales drawing 2005281000-SD rev C, sheet 4,
        section B-B, fourth review): both contact points are on the lower beam and point
        up, which confirms bottom contact, and the cable enters from the actuator side,
        opposite the solder tails. The drawing has no pin-1 mark, so the board's pad
        numbering defines pin 1. The words used for the actuator differ (the KiCad library
        describes the footprint as "Easy-On BackFlip", a note written here on 2026-12-20
        called the part front flip, the schematic field says "flip lock"); the drawing's
        section is what counts. **Still open:** whether the carrier cable is a same-side or
        an opposite-side type, to be checked on the physical part before the cable is
        ordered (Sourcing, "To fix at order time"). The placement does not depend on it.
        Pinout `GND 5V GND TX RX EN QUIET GND`, hold-downs to
        GND. 100 Ω series on TX, RX, EN and QUIET; test pads on the connector side of every
        signal and 5 V. TX/RX are named from this module's side.
  - [x] **`mag.kicad_sch` — RM3100 triad**, instanced as `MAG1..3` on the root. Per instance:
        MagI2C 13156 (`attinav:RM3100_MagI2C`), 2× Sen-XY-f + 1× Sen-Z-f, **6× 121 Ω** in
        series with each DRV pin (IN pins direct to the coil, Z polarity: ZINN ↔ pin `1_POL`;
        Y coil connections swapped on 2026-12-20 to follow PNI Figure 4-4 — see README,
        "Magnetometer coil polarity"),
        **REXT 33 kΩ** to GND, 2× 100 nF on DVDD + 10 µF bulk, **AVDD via TPS22917DBV load
        switch** (U1, U3, U5; EN = sheet pin `AVDD_EN`). The solder-jumper bypass (JP1–JP3)
        was removed on 2026-12-21: with QOD tied to VOUT, a closed jumper and the switch
        off drew 22 mA through the 150 Ω discharge path (TI SLVSDW8B), 10 mm from the
        coils, and a wire from the test point does the same job on the bench.
        **Changed 2026-12-21, replacing "CT 1 nF to GND, QOD open":** the 1 nF CT
        capacitors C1, C7, C13 go from CT to `+3V3`, the switch's VIN, as TI's pin table
        asks (SLVSDW8B: "Connect capacitor from this pin to VIN"), and QOD (pin 5) is tied
        to VOUT (pin 6), which TI allows in order to use the internal discharge
        resistance: `AVDD_SW` is now actively discharged when the firmware cuts a triad.
        Side effect: with the stock symbol `Power_Management:TPS22917DBV`, which types
        QOD as open collector, ERC reported "Pins of type Open collector and Power output
        are connected" on U1, U3 and U5. The connection is the one TI describes, so U1,
        U3 and U5 now use the project symbol `attinav:TPS22917DBV_QOD` (same pin
        positions, QOD passive, in `components/attinav/attinav.kicad_sym`), placed by
        hand in eeschema on 2026-12-21 with the same references, footprint and BOM
        fields; the footprints were re-linked by reference. Netlist and board copper
        are unchanged by the swap, and the three errors are gone. Then
        1 µF + 100 nF on AVDD, **PT1000 (0603) + 10 kΩ 0.1 % divider → sheet pin `TEMP`**.
        Sheet pins: `SCLK MOSI MISO SSN DRDY AVDD_EN TEMP`. Root nets: `SPI_SCLK/MOSI/MISO`
        shared, `CS_MAGn DRDY_MAGn AVDD_ENn TEMP_MAGn` per instance (dangling until the MCU
        sheet exists — expected ERC noise). Netlist verified: every coil node = coil pin +
        IN pin + resistor pin, in all three instances.
  - [x] ~~`+3V3`/`GND` "power pin not driven"~~ — resolved by the power sheet (LDO
        `OUT` is `power_out`, `PWR_FLAG` on `GND`); confirmed gone in kicad-cli ERC.
  - [ ] **Open from the mag sheet:** the `attinav` library symbols carry **no default
        Footprint field** (footprints were set per instance and had to be restored once
        after a manual redraw) — set them in `attinav.kicad_sym` (symbol editor) so future
        placements inherit them.
- [x] Read the PNI manual for REXT value (**33 kΩ**, R07 §4) — cycle-count configuration is
      firmware (CCX/CCY/CCZ registers), not schematic
- [x] **Package and variant decided (2026-11-01): STM32U575RGT6, LQFP-64, non-Q (LDO
      only, VCAP pin).** LCSC C5270980 in stock; the U585RIT6 is pin-identical and remains
      the drop-in upgrade. Superseded options: consigning the U585RIT6, or the LQFP-100
      VIT6Q wired LDO-only. QFN-48 was pin-marginal for 3× CS/DRDY + 2× CS + UART + USB + SWD.
      **Q/non-Q are not interchangeable on one footprint** (DS13737 Fig. 11/12): pins 24–27
      shift (PC4/PC5/PB0/PB1 → PB0/PB1/PB2/PB10), 28/29 become VLXSMPS/VDDSMPS, 30 VCAP →
      VSSSMPS, 31 VSS → VDD11, 32 VDD → VSS, 33 PB12 → VDD, 62 PB9 → VDD11. A dual-fit
      layout is possible (ground 28/29, VDD on 33, 2.2 µF on 62, solder-jumper options on
      30/31/32, PB2/PB9/PB10/PB12 sacrificed) but not worth it while the Q LQFP-64 is the
      scarcer part — keep as a future option only. **Dropped 2026-12-20:** the Q variant
      will not be used, and the pins it would have needed are assigned below.
- [x] **Pin budget and assignment — `mcu.kicad_sch`, 2026-11-01, remapped 2026-12-20.**
      32 signal pins used of ~50 GPIO; 14 spare pins left no-connect. The remap puts each
      signal on the side of the MCU its peripheral sits on (magnetometer and accelerometer
      lines north and east, gyro lines south), after a placement review measured the old
      map at 305 ratsnest crossings against 154 for this one. It uses PB2, PB10, PB12,
      PC4 and PC5, which the dropped Q-package option had reserved. Alternate functions
      were checked against the STM32U575RG pin data.

      | Function | Pins | Net |
      |---|---|---|
      | SPI1 → 3× RM3100 | PA5 SCK, PA7 MOSI, PA6 MISO | `SPI_SCLK/MOSI/MISO` |
      | Mag chip selects (100 k pull-ups R37, R38, R39) | PC6, PC2, PB2 | `CS_MAG1..3` |
      | Mag data-ready (EXTI 7, 1, 0 — distinct lines) | PC7, PC1, PB0 | `DRDY_MAG1..3` |
      | Mag AVDD switches | PC8, PH1, PC4 | `AVDD_EN1..3` |
      | Pt1000 dividers (ADC1_IN16, IN1, IN14) | PB1, PC0, PC5 | `TEMP_MAG1..3` |
      | SPI2 → 2× SCA3300 + ICM-42688-P + SCH16T-K20 | PB13 SCK, PB15 MOSI, PB14 MISO | `ACC_SCLK/MOSI/MISO` |
      | Accel / IMU chip selects (4.7 k pull-up R41 on `CS_ACC1`, 100 k pull-up R40 on `CS_IMU`, none on `CS_ACC2`), IMU interrupt (EXTI 9) | PB12, PC3, PB10; PC9 | `CS_ACC1`, `CS_ACC2`, `CS_IMU`; `IMU_INT` |
      | Gyro chip select, reset, data-ready (PD2 is EXTI line 2, not enabled: the gyro is held in reset) | PC12, PB8, PD2 | `CS_GYRO`, `GYRO_RST`, `GYRO_DRY` |
      | Carrier UART (LPUART1, wake-capable) | PA2 TX, PA3 RX | `UART_TX`, `UART_RX` |
      | `QUIET` (open-drain out) | PA15 | `QUIET` |
      | USB FS device | PA11 DM, PA12 DP | via USBLC6-2SC6 to the JST SH header |
      | SWD + SWO (Tag-Connect TC2030-NL pads, no connector body; wired for the TC2030-CTX-NL cable, see Sourcing) | PA13, PA14, PB3, NRST | — |
      | BOOT0 (10 k pull-down, jumper to +3V3 = DFU) | PH3 | — |
      | Status LED | PA0 | — |
      | Spare on test pads (ADC-capable) | PA1, PA4 | `TP_PA1`, `TP_PA4` |
      | Tied to ground (UCPD dead-battery input, since 2026-12-21) | PB5 | `GND` |
      | Supplies | VDD ×3 + VBAT ← `+3V3`; VDDA ← `+3.3VA`; VDDUSB ← `+3V3`; VCAP 4.7 µF | — |

      The EXTI lines in use are 7, 1 and 0 for the magnetometers and 9 for the IMU, as in
      `software/firmware/attinav-fw/src/board.rs`.

      **Chip-select pull-ups, added 2026-12-20:** R37 (`CS_MAG1`), R38 (`CS_MAG2`), R39
      (`CS_MAG3`) and R40 (`CS_IMU`), 100 kΩ to `+3V3`, so that these four devices stay
      deselected while the MCU is in reset or in the ROM bootloader. All are more than
      10 mm from any coil (R38 12.5 mm, the others 17 mm or more).

      **R41, 4.7 kΩ from `CS_ACC1` to `+3V3`, at (134.75, 113.75).** With BOOT0 high the
      ROM bootloader makes PB12 the SPI2 chip-select input with a 30–50 kΩ pull-down and
      PB14 the SPI2 data output (AN2606 Rev 71 Table 230, DS13737 Rev 10 Table 93). The
      SCA3300's CSB pull-up is only 7.5–36 µA (Doc 3165 Rev 3 Table 7), so U13 could be
      selected while the MCU drives the same MISO net. Contention is probable, not
      proven. `CS_ACC2` (PC3) and `CS_GYRO` (PC12) are not touched by the bootloader and
      rely on the internal pull-ups of their parts. The full reasoning is in README,
      "Architecture".

      **PB5 (pin 57) tied to GND, 2026-12-21** (fifth review). DS13737 Rev 10, Table 26,
      note 4: *"After reset, a pull-down resistor (Rd = 5.1 kΩ from UCPD peripheral) can
      be activated on PA15 and PB15 (UCPD1_CC1, UCPD1_CC2). The pull-down on PA15
      (UCPD1_CC1) is activated by high level on PB5 (UCPD1_DBCC1). The pull-down on PB15
      (UCPD1_CC2) is activated by high level on PB14 (UCPD1_DBCC2). This pull-down control
      (dead battery support on UCPD) can be disabled by setting UCPD_DBDIS = 1 in the
      PWR_UCPDR register."* PA15 is `QUIET`, open drain with its pull-up on the carrier,
      and PB5 was a floating no-connect: `QUIET` could have been pulled low, that is
      asserted, through every reset and for as long as NRST is held or the ROM bootloader
      runs. With PB5 on ground the pull-down on PA15 cannot be switched on. PB14 and PB15
      are `ACC_MISO` and `ACC_MOSI`: a 5.1 kΩ pull-down can be present on `ACC_MOSI` during
      reset when `ACC_MISO` is high, and is harmless there, the line being an input of the
      sensors. On the firmware side embassy-stm32 is reported (by the reviewer, from
      `ucpd.rs` of version 0.6.0; not re-read here) to set the disable bit during
      initialisation by default; the tie covers the time before that. On the board: a
      0.2 mm F.Cu track from pad 57 north under the package to a GND via at
      (140.9, 124.3). U9 was deleted and re-created from the schematic for this and
      refreshed from the library; only pad 57 differs from before.

      Note for firmware: the `TEMP_MAGn` dividers are fed from `+3V3` while VREF+ = VDDA =
      `+3.3VA` (11–16 mV lower). Measure ratiometrically against VREFINT, or accept the fixed
      scale error of about 0.3–0.5 % — only relative temperature matters for compensation.
- [ ] **Design for bring-up** — needed now that there is no prototype:
  - [x] **USB device port on the MCU's USB OTG FS** — streaming raw counts during calibration
        development is far faster than BLE through a carrier that does not exist.
        **Changed 2026-11-01: not a USB-C receptacle.** Every USB-C/micro receptacle has a
        stainless or nickel-plated steel shell, which violates the non-magnetic-hardware
        rule even at the rear of the board. The port is a **4-pin JST SH 1.0 mm (SM04B-SRSS-TB,
        all-plastic body, phosphor-bronze contacts) carrying VBUS / D− / D+ / GND to a
        pigtail** ending in a USB-A or USB-C plug. ESD: **USBLC6-2SC6** (replaces the
        TPD4E05U06 idea; only two data lines to protect). No CC resistors on the board: use a
        pigtail with a USB-A plug, or a C plug that carries its own Rd. **BOOT0 solder jumper
        to +3V3 gives USB DFU** without the SWD probe.
  - [x] **Standalone bench power** — USB `VBUS` OR-ed into `+5V` and a solder jumper
        `+5V`→`EN` on the power sheet; the board runs from USB alone with the jumper closed.
        **Close JP5 only with no carrier attached**: a carrier that drives `EN` low
        against the closed jumper draws 50 mA through R33 (100 Ω, 0402), 0.25 W in a
        part rated 1/16 W. **Carrier rule:** while the module is unpowered the carrier
        must not hold `UART_RX` (PA3) above 3.6 V (DS13737 Rev 10, pin without supply);
        PA15 tolerates 5 V
  - [ ] **Test points**: each supply rail (done on the power sheet: `+5V`, `+3V3`, `+3.3VA`,
        `EN`, `GND`), SPI bus, DRDY per MagI2C (MCU sheet)
  - [ ] **Raw-count path in the protocol from day one** — calibration needs it
  - [ ] **Magnetometer sign check on the first board, before any calibration** — the
        table of expected raw signs is in README, "Magnetometer coil polarity". PNI's
        documents do not settle the absolute sign
- [x] **Power path — `power.kicad_sch`, done 2026-11-01.** `5V_FFC` and USB `VBUS` are
      **Schottky OR-ed** (2× PMEG2010AEH, SOD-123F) into `5V_OR`, **TVS on each input**
      (SMF12A on `5V_FFC`, SMF5V0A on `VBUS`), then, since 2026-12-21, the **over-voltage
      switch NCP360SNT1G** (U12, opens above 5.43–5.9 V; see the
      [risk register](#risk-register)) into `+5V`, then **TPS7A2033PDBVR** (300 mA, 7 µVrms, high
      PSRR, 6.0 V recommended and 6.5 V absolute maximum in; LCSC
      C2862740 — genuine TI only, two clones share its `2AZF` marking) → `+3V3`.
      10 µF in / 10 µF + 1 µF out. **`EN` high = on**, 100 kΩ pull-down (board off when the
      carrier floats the line), **solder jumper `+5V`→`EN` for standalone bench power**.
      There is no PMOS gate. `+3.3VA` for the accelerometers and VDDA is an
      **RC split (4.7 Ω + 22 µF + 100 nF), not a ferrite bead** — no magnetic material,
      11–16 mV drop at the 2.4–3.4 mA the net really feeds (two SCA3300 and the ADC on VDDA;
      corrected 2026-12-21 from "~60 mV at ~12 mA"); the 0603 land takes a bead if ever
      wanted.
      Mag AVDD switches stay on `+3V3` (MagI2C 0.1 V AVDD/DVDD tracking rule, and the coil
      drive current would not tolerate the RC). PWR_FLAG on `+5V`, `+3.3VA`, `GND`; test
      pads on every rail and `EN`. Root labels `5V_FFC`, `VBUS`, `EN` wait for the
      interface and MCU sheets. Document the module current draw once the MCU sheet exists.
- [ ] **No crystal, no RTC.** USB FS on HSI48 + CRS; SPI on the internal oscillator; the
      carrier sends wall-clock time at power-up and the module timestamps relatively.
- [ ] **STM32U575RGT6 is a non-Q part: internal LDO only, 4.7 µF on VCAP, no SMPS pins,
      no inductor.** The AN5373 LDO-only wiring below applies only if a Q variant is ever
      substituted: VDDSMPS, VLXSMPS and VSSSMPS → VSS; each VDD11
      pin → 2.2 µF + 100 nF to GND; **no 2.2 µH inductor**; leave `PWR_CR3.REGSEL = 0`
      (LDO is the reset default). The no-buck rule is about the inductor on the board,
      not the silicon.

---

## Phase 5 — Layout, in this order

1. [x] Board outline + mounting/datum features — 110 × 40 mm, dowel holes H1 and H2,
       screw holes H3 and H4. No enclosure exists: the holes follow the assumed zoning
2. [x] **Place the 3 coil clusters first, maximally separated.** Everything works around them
3. [ ] Per cluster: **the three coils of a triad as close together as possible** (PNI:
       minimises gradient error across the triad), MagI2C within 10 cm, the two
       ASIC→coil traces routed as a tight pair, and **decoupling at the ASIC — capacitors
       kept away from the coils**. **Orient each triad with its MagI2C on the chassis (+x)
       side** — keeps every coil ≥10 mm from the aluminium and points all three SPI runs at
       the MCU
4. [x] Sen-Z-f: **polarity indicator orientation is critical** (Sen-XY-f is insensitive).
       Follow the NED layout in manual Figure 4-4. Sen-Z-f **may be bottom-mounted** with
       ZDRVN/ZDRVP swapped — an option for managing its 6.35 mm height.
       *Done 2026-12-20, top-mounted:* the review found the Y coils L2, L5, L8 connected
       against Figure 4-4 (left-handed triads); they were turned 180° and YINP now crosses
       YINN once on B.Cu in each triad. The Sen-Z-f F.Fab chamfer, a mirror image of PNI
       Figure 3-4, was corrected. The absolute sign stays open until the first board:
       README, "Magnetometer coil polarity"
5. [x] Accelerometers near the mechanical datum, close together (same temperature, same
       stress). **Orient each SCA3300 so the sight axis lies along its X or Y axis, never Z.**
       Offset temperature dependency is ±10 mg on X/Y but **±15 mg on Z**, and inclination
       error is dominated by the axis along the sight line — a free 1.5× on the budget's
       largest term. **Rotate the pair 90° about board Z** relative to each other
       (U13 at rotation 0, U14 at rotation 90): the sight axis is then on a different
       in-plane axis of each part, which turns an error common to one in-plane axis into a
       visible disagreement. This item used to say "about the sight axis"; that would need
       a part on edge and is not what the board does, so both Z axes stay parallel and the
       steep-shot case is not improved (README, "Accelerometer: SCA3300 over ADXL355").
       Use the **SCA3300 internal die sensor** for its own temperature compensation.
       *As placed 2026-12-21:* U13 (129.0, 108.75), U14 (151.75, 108.75), 22.75 mm
       centre to centre with the IMU between, moved so that only ground is on F.Cu
       between the pad rows of both parts (Murata Doc 3165). Their land pattern was
       corrected on 2026-12-21 (Phase 3). U14 is 4.45 mm from the centre of screw hole H3 and
       U13 4.95 mm from dowel hole H1; the MCU body is 3.8 mm from U14 and 3.4 mm from
       U13. Mounting stress and MCU heat at the accelerometers are bring-up watch items
6. [x] MCU, LDO, interface last
   - **SCH16T gyro:** at the rear, ≥ 35 mm from any coil (Ni-plated lead frame) and
     clear of the accelerometers (heat), with its SPI side facing the side SPI2 leaves the
     MCU. Capacitors on the top layer beside their pins. **No plane under the package**
     (Murata Doc 11624 Rev 3 §8.2, the K01 datasheet; the K20 wording is not public):
     rule area `U11_no_plane` opens In1–In4 and the B.Cu pour under the body; ground
     vias may sit in it; since 2026-12-22 no track crosses it, the gyro's own signals
     included (Phase 5 status). The area is 0.15 mm narrower than the
     body on each long side; accepted, since Murata names no dimension (README, hygiene
     rule 9).
   - **FFC connector:** tails inboard, body toward the rear edge, so the cable leaves
     rearward. Front flip or back flip is to be read off the Molex drawing (Phase 4).
7. [ ] Planes: **no pour keepout.** Keep GND under the coils, but route so no
       unrelated return current passes beneath them
8. [x] Keep the tight In2(+3.3V)/In3(GND) 0.1 mm plane pair

A ticked box means the step was carried out and can be read off the board file (positions,
rotations, pad nets, zones), not that it was reviewed. Items 3 and 7 are placed and
routed too, but what they ask for (tight coil pairs, no foreign return current under the
coils) needs a reader, so they stay open until the layout review.

**Review points left as they are (decisions of 2026-12-20).**

- **No series resistors on SPI1.** The firmware sets the SPI pins to the slowest GPIO
  speed (rise and fall up to 17 ns at 50 pF, DS13737 Rev 10 Table 96), and no SPI
  transaction runs while a triad integrates. Nothing is measured; if the edges turn out
  to matter the bus has no footprint to take a resistor.
- **The six 100 nF and C12 stay 8.5–9.2 mm from a coil**, inside the 10 mm rule, with
  nickel terminations (C1, also inside, is a non-magnetic part since 2026-12-21), and the load switches U1 and U3 stay at 9.7 mm: see
  [Sourcing](#sourcing--bom-state-2026-12-20).
- **No test points on the chip selects.** SCK, MOSI, MISO of both buses and the DRDY
  lines have pads; a chip select can be probed at its pull-up resistor or at the part.
- **Four decoupling capacitors 3.5–4 mm from their pin** are accepted: README,
  "Decoupling distances accepted as placed".

**Fifth review, 2026-12-21.** Result: nothing to change on the board, in the netlist or
in the footprints; all 524 pads are reached by copper of their own net. The one hardware
decision it led to is PB5 tied to ground (Phase 4, MCU pin table). Three points were
recorded and left as they are:

- **C60 reaches U11 pin 18 only through vias and the `+3V3` plane.** C60 (100 nF 0402) has
  one via per pad, (133.5, 131.35) on GND and (133.5, 133.65) on `+3V3`, and no F.Cu track
  to the gyro. C59 (1 µF 0603) is 0.68 mm from pin 17, pad edge to pad edge, on a direct
  F.Cu track that also feeds pin 18. Accepted.
- **A short ground stub at U14 pads 11 and 12.** After the land pattern moved the pads
  (Phase 3), the two GND tracks still begin at x = 147.81, so their rounded ends stand
  0.155 mm beyond the outer edge of the pads. Ground on ground, cosmetic; open.
- **C42 on `VCAP` checked on 2026-12-21: fine.** C42 is the 4.7 µF capacitor on the
  MCU's `VCAP` pin (the core regulator's output), a 0603 X7R 16 V ±10 %, Murata
  GRM188Z71C475KE21D. DS13737 Rev 10 (p. 151) asks for 4.7 µF ±20 %, ESR below 20 mΩ,
  rated 10 V or more. The part loses 1.9 % at 1.21 V and its ESR is 5.5 mΩ. Closed.

**Status 2026-12-21:** placement done and checked (no courtyard overlap, bodies ≥ 2.5 mm
from the edge). **Grid rule:** footprint origins on a 0.5 mm grid by default, 0.25 mm
where the space is tight; as placed all 150 origins are on the 0.25 mm grid and 53 of
them on the 0.5 mm grid. **Routing done by hand, not independently signed off**: the
earlier routing was removed when the placement and the MCU pin map changed, and every net
was routed again the same day; later that day the two accelerometers were moved, their
neighbourhood re-routed and the four chip-select pull-ups added, then the Y coils were
turned and R41 added. On 2026-12-21 the CT capacitors of the load switches were re-netted
to `+3V3` and QOD tied to VOUT: C1, C7, C13, U1, U3 and U5 were deleted and re-created
from the schematic at the same positions (the board update refuses to re-net a pad on a
routed net), and each CT capacitor now has a `+3V3` via 0.67 mm west of its pad 1, where
the GND via was. `FFC_QUIET` and `FFC_EN` were routed away from H2. Then the SCA3300 land
pattern was corrected (Phase 3) and C59 became a 0603. The fourth review then found
three vias inside solder-paste pads, where the hole draws solder away from the joint, and
they were taken out the same day: the `+3V3` via of C59 pad 2 is now at (135.1, 134.3),
0.575 mm south of the pad edge; C59 pad 1 has no via of its own any more and reaches
ground on F.Cu through C60's via at (133.5, 131.35), keeping its direct F.Cu track to
U11 pin 16; the ground via of U13 pad 11 moved to (127.5, 106.5), 0.705 mm from the pad.
Three via rings, not holes, still touch a pad of their own net and are accepted: at R39
pad 1 (`+3V3`, 0.13 mm of overlap), R39 pad 2 (`CS_MAG3`, 0.02 mm) and R37 pad 2
(`CS_MAG1`, 0.03 mm). These vias are tented and cannot move, boxed in on B.Cu by
`DRDY_MAG3`, the CT track, `AVDD_EN1` and `CS_MAG3`. No via hole lies inside a paste pad
any more (own parsing of the board file, every via against every SMD pad). The board
file now
held 150 footprints, 1543 track segments and 258 vias after that. Last, PB5 was tied
to ground (Phase 4, MCU pin table): U9 was re-created from the schematic and a 0.2 mm
track and one GND via added. The board file now
held 150 footprints, 1546 track segments and 259 vias. On 2026-12-21 the over-voltage
switch was added in the south-east corner: U12 at (157.25, 147.75), C61 at
(157.25, 144.5) and C62 at (158.75, 144.5). The OR node (`5V_OR`) kept the old `+5V`
copper from the two Schottkys and reaches U12 on B.Cu, north and east of H2; the
switched `+5V` returns on B.Cu to a via on the C28–TP6 track, because the `EN` track
closes the corner on F.Cu. To make room, TP2, TP3 and TP4 moved 2.5 mm west, to
(149.0, 148.0), (151.5, 148.25) and (154.0, 148.25), with their three tracks. D5 and D7
were re-created from the schematic at their old positions, since the tool does not
re-net a routed pad. The closest non-ground copper to H2 is unchanged (2.60 mm, H14).
The board file now
held 153 footprints, 1566 track segments and 264 vias. With the three bypass jumpers
and their `+3V3` stubs removed (2026-12-21) it
held 150 footprints, 1563 track segments and 261 vias. On 2026-12-22 the power corner
was re-laid out, because a review found that the switch as first placed broke two
rules: U12, C62 and C61 sat 0.80, 0.85 and 2.35 mm from the board edge (rule: bodies
≥ 2.5 mm), and four soldered pads were 2.78 to 2.90 mm from the centre of dowel hole
H2. The parts now stand in one column west of x = 157.5, in the order of the current:
D5 at (152.75, 137.25) with its cathode to the south, C61 at (152.5, 140.25), U12 at
(155.75, 139.0), C62 at (155.5, 136.0), C28 at (155.5, 134.5), U8 at (155.75, 131.5),
then C25 at (153.0, 130.5), C24 at (153.5, 128.5) and R27 at (156.5, 128.75). `+5V`
runs on F.Cu at x = 154.8 from U12 pin 5 past both capacitors to U8 pin 1. The parts
without a body went to the east strip: TP9 at (158.5, 130.5), JP5 at (158.5, 143.5)
and TP6 at (158.5, 146.75), fed from the `+5V` column on B.Cu; the `EN` track runs
north at x = 157.35 between the column and the strip. Every body in the corner is now
2.8 mm or more from the edge, and the closest soldered pad that is not ground is
3.24 mm from the centre of H2 (H14). No footprint was re-created. The board file now
held 150 footprints, 1542 track segments and 260 vias, signals on F.Cu and B.Cu only.
The same day the custom rule `mounting_hole_copper_pullback` was added: the four
planes and the B.Cu pour now stop 0.75 mm from the walls of H1 to H4 instead of
0.25 mm (20 gaps measured in the fills; each plane is still one piece). Last, the
four tracks that crossed the gyro's no-plane window without a reference plane
(`ACC_MOSI`, `ACC_SCLK`, `GYRO_DRY` along its west edge and `GYRO_RST` across it) were
moved out of it. `ACC_MISO`, `ACC_SCLK`, `CS_GYRO` and `ACC_MOSI` now run on B.Cu
under the west pad row of U11, at x = 136.25, 136.8, 137.4 and 138.0, over the In4
ground plane, and come up through vias west of the pads; `GYRO_DRY` takes the F.Cu
strip between the pads and the window at x = 138.05; `GYRO_RST` runs along y = 127.5
and down the east strip at x = 147.95. No track and no via lies inside the window any
more (checked on the track centre lines; the nearest track edge is 0.125 mm outside).
The board file then held 150 footprints, 1544 track segments and 260 vias. Three
ground vias were added at (148.0, 73.25), (148.0, 85.25) and (148.25, 98.0): the
115 mm² island of the B.Cu pour between the two bundles of magnetometer tracks hung
on two vias near y = 92 only, which left its ends as 20 mm stubs. The board file then
held 150 footprints, 1544 track segments and 263 vias.
After the eighth review, on 2026-12-22: the MagI2C lands (U2, U4, U6) were narrowed
from 0.25 to 0.20 mm, PNI's maximum (Doc 1017252 V16.0, Fig 3-8), which widens the gap
between lands from 0.15 to 0.20 mm; they are 0.85 mm long with 3.00 mm between the
inner ends (PNI's minimum) and 4.70 mm over the outer ends. PNI's typical 0.90 and
4.80 mm were tried and left 0.125 mm to the fan-out tracks that run along the pad
ends, under the 0.15 mm rule, so the outer ends stayed where they were. The silkscreen
rectangles of the nine coil footprints lay under the coil bodies and were removed (ink
under a part that sits on the board can tilt it); the polarity dots stay. Three
fiducials were added (see Manufacturing). Four vias overlapped a solder pad: R39 moved
0.25 mm east to (143.0, 101.25), clear of the `CS_MAG3` via, and its `+3V3` via was
replaced by an F.Cu track from C13 pad 1; the `CS_MAG1` via moved from R37 pad 2 to
(132.45, 103.35); the ground via between C28 and C62 had no room and was removed, the
two pads now reach the ground via at U8 (155.75, 133.66) by a 0.3 mm track. The board
file then held 153 footprints, 1551 track segments and 261 vias. The same day a fifth
hole, H5, was added at (140.0, 61.5) as a support for the magnetometer end of the board
(housing requirement H16); no track or via moved. The board file now holds 154
footprints, 1551 track segments and 261 vias.
The board name and revision went on the front silkscreen the same day: "ATTINAV Rev A"
and "2026-12", 1.2 mm high, at (128, 84) and (128, 86.5), in the empty area west of
triad C, clear of every pad and courtyard. The board's title block reads Attinav, revision A, 2026-12-22, and
so do the six schematic sheets. Pins 1 and 8 of J4 are marked on the front silkscreen, beside the contact
tails (1.0 mm text at (135.0, 141.75) and (144.3, 141.75)): the Molex part carries no pin-1 mark, and the
marks only help to check a cable, they do not choose its type.
Re-creating D5 and D7 had dropped their SMD fabrication attribute, which would have
left them out of the pick-and-place file, and made the reference texts of D5, D7, U12,
C61 and C62 visible; both were put right by hand in KiCad the same day, and the `LCSC`
fields pushed to the footprints. Last, TH1, TH2 and TH3 were re-created with the
dedicated Pt1000 footprint at their old positions; counts and copper are unchanged.
The figures below hold for the board after that.
`kicad-cli pcb drc` with refilled zones, every severity and the schematic-parity test,
after the changes of 2026-12-22: 0 errors, 0 unconnected items, 6 design-rule warnings
and no schematic-parity warning. FID1–FID3 are out of the BOM, with their reference
texts hidden; the 22 test pads are out of the BOM and of the position file, on the
symbols and on the footprints. A trial export gives a BOM without any of them and an
SMD-only position file of 121 parts and the three fiducials. The Konnect
footprint refresh of that day had dropped the pin function and pin type of the pads of
L1–L9, U2, U4 and U6 and left twelve library-mismatch warnings; KiCad's own "Update
Footprints from Library" and "Update PCB from Schematic", run by hand the same day,
restored both and changed no copper, pad net or placement (compared with the board
before)
(the reference texts of TH1–TH3 hidden again and the `LCSC` fields of TH1–TH3, C1, C7
and C13 pushed to the footprints by hand in KiCad, 2026-12-21).
The six: 1 silkscreen over copper (the board silkscreen line at y = 95 over R17 pad 2;
the polarity circles of L1, L4 and L7 no longer touch the smaller Pt1000 pads), 1 silkscreen
overlap (that line against U6's rectangle), 1 silkscreen to board edge (the same line),
and 3 footprints that differ from their library copy (J1, U10, U14). U14 differs only
in how the refresh wrote its rotated courtyard and silkscreen rectangles (corners
swapped, same geometry). Nineteen reference texts had become visible on F.SilkS on the
footprints re-created or added on 2026-12-20 and 21 (C1, C7, C13, U1, U3, U5, U9,
R37–R41) and on C56–C60, U11 and J1, and accounted for 43 further warnings. All nineteen
were hidden by hand in KiCad on 2026-12-21; no reference text is left
on F.SilkS. The 118 parity warnings were all "Missing symbol field
'LCSC' in footprint"; one "Update PCB from Schematic" with the field update enabled, on
2026-12-21, cleared them and changed no copper, pad net or placement (compared with the board before).
Items 6 and 7 above guided the routing but are still to be checked by eye
before fabrication. No board has been built.

---

## Phase 6 — Verification

- [x] Set real design rules — raise `min_clearance: 0.0` and `min_track_width: 0.0`
      to JLCPCB's 6-layer capability (table in
      [Manufacturing at JLCPCB](#manufacturing-at-jlcpcb)). Suggested: clearance 0.15,
      track 0.15, via 0.3/0.5, NPTH ±0.08, hole position ±0.075
- [x] **Set `copper_finish` to OSP** in the board stackup. The default `"None"` lets
      the fab choose ENIG and its 3–6 µm of ferromagnetic nickel. Select
      **JLC06161H-3313** as the stackup
- [ ] Verify via `kicad-cli` netlist parsing, **not** the audit tools
      (see README → Tooling caveats) — done on 2026-12-20 for SPI bus membership, chip
      selects and pull-ups, `+3.3VA` and the BOM fields only; a full pass is still owed
- [x] 3D check: SEN-Z is 6.35 mm tall, the tallest part on the board — nothing to
      check on the board itself (no part above it, nothing on the back); passed to the
      housing as requirement H15 on 2026-12-22
- [x] ERC + DRC clean — 2026-12-21: DRC 0 errors, 0 unconnected items, 6 design-rule
      warnings and no schematic-parity warning (BOM fields pushed to the
      footprints the same day, see the Phase 5 status). **ERC: 0 errors, 2 warnings.** The
      warnings are U10 pin 9 and U9 pin 57 (PB5), both bidirectional pins tied to GND
      against the `PWR_FLAG`, accepted
- [ ] **Independent layout review and sign-off** — not done. The hand routing has been
      checked by DRC, not by a second reader
- [x] Hide the reference texts visible on F.SilkS that are not meant to show — all
      nineteen were hidden by hand on 2026-12-21 (C1, C7, C13, C56–C60, J1,
      R37–R41, U1, U3, U5, U9, U11)
- [x] Put U13 back on the library symbol — done in KiCad on 2026-12-22 ("Update
      Symbol" on U13). The detached copy `SCA3300-D01_1` is gone from `accel.kicad_sch`
      and U13 and U14 share `attinav:SCA3300-D01`; the netlist is identical (127 nets)
      and ERC unchanged. Saving from KiCad also re-wrote `power.kicad_sch` and one note
      of `mag.kicad_sch` in KiCad's own formatting, with no change of content
- [ ] **Fabrication order: vias under U2, U4 and U6 filled and capped, solder mask over
      them** — see [Manufacturing](#vias-under-the-magi2c-die-pad--fabrication-requirement)
- [ ] Decide the open sourcing items (capacitors, resistors and load switches with nickel
      near the coils, Pt1000 pad stack) — see
      [Sourcing](#sourcing--bom-state-2026-12-20)

---

## Phase 7 — System

- [ ] Carrier interface spec: quiet-window protocol, raw + calibrated streams, shot sequencing
- [ ] Non-magnetic hardware specified in the BOM
- [ ] Alignment datum to the sight axis defined and toleranced

---

## Parallel track — start now

**Board-independent and on the critical path.** Neither sensor hits target on factory
calibration, so the error budget depends entirely on this.

- [ ] Implement the **full Heeb/DistoX calibration model**: mag offset + 3×3, accel
      offset + 3×3, and the mag↔accel frame rotation
- [ ] Multi-temperature calibration and interpolation — **this is where Rev A beats the
      commercial instruments**, and it is firmware, not hardware
- [ ] Temperature chamber procedure (cooler + ice packs, low oven, 3 points over 0–30 °C)
- [ ] Quality metrics: gradiometer residual, `\|a\|` vs 1 g, `\|B\|` vs IGRF, gyro motion flag
- [ ] Absolute verification method: surveyed baseline or solar sighting. A smartphone
      supplies what both need with no app development — position → IGRF/WMM expected
      \|B\|, dip and declination, plus precise time and position for solar azimuth

Having the solver drafted and ready the day boards arrive is what keeps bring-up short.

---

## Risk register

Going straight to the full board moves two risks from "cheaply retired" to "managed".

| Risk | Impact | Mitigation |
|---|---|---|
| **SEN-Z placement tilt** | Non-orthogonality → azimuth error | Footprint from PNI manual; 3 clusters cross-check each other via gradiometer residual; prefer professional assembly; ask assembler for a coplanarity spec; build multiple units to characterise spread |
| **Footprint error found only after fab** | Respin + long lead time | Physical-part verification in Phase 3; order parts for 3+ builds |
| **Calibration firmware unproven on hardware** | Long bring-up | USB raw streaming (JST SH pigtail), standalone bench power, test points; solver and client written and run against the simulator only |
| **Board area insufficient for cluster separation** | Weak gradiometer baseline | Retired by the layout: baselines 25.0 mm (A–B) and 33.9 mm (A–C, B–C) on 110 × 40 mm, 3.4× margin on the long ones. The transverse baseline is the short one |
| **Hand-routed layout not independently reviewed** (2026-12-20) | An error DRC cannot see (return paths under the coils, coil polarity, a wrong footprint) reaches fabrication | Review and sign-off before ordering (Phase 6); physical-part check of the footprints (Phase 3) |
| **Accelerometer residual of 0.61 mg after temperature calibration is an allocation** | Both the azimuth and the inclination budget rest on it; at 1 mg neither target is met | Multi-temperature calibration; measure on the first boards before claiming any accuracy |
| **Mounting stress and MCU heat at the accelerometers** | Offset shift with screw torque; temperature difference between U13 and U14 | U14 is 4.45 mm from hole H3, the MCU 3.8 mm from U14 and 3.4 mm from U13. Watch at bring-up; not solved |
| **Nickel-terminated parts inside the 10 mm coil rule** | Static hard iron: calibrated out, but against the stated rule, and it adds to what calibration has to absorb | Open: seven capacitors at 8.5–9.2 mm (C1 is non-magnetic since 2026-12-21), load switches U1 and U3 at 9.7 mm, eighteen 121 Ω resistors at 3–7 mm. See [Sourcing](#sourcing--bom-state-2026-12-20) |
| **A 5 V surge can exceed the LDO's input rating** (closed on the schematic and board 2026-12-21, unproven on hardware) | TPS7A20 `VIN`: 6.0 V recommended, 6.5 V absolute maximum (SBVS338H). A TVS with a 5 V stand-off breaks down at 6.40–7.1 V and clamps at 9.2 V: it cannot keep a surge within that maximum | Over-voltage switch U12 (NCP360SNT1G) between the Schottky OR node and the LDO: opens above 5.43–5.9 V within 1.5 µs, stands 21 V; D6 became a 12 V TVS so that a wrong supply on the FFC (up to 12 V, continuously) leaves the board off and undamaged. **Not covered:** more than about 6 V sustained on `VBUS` (D8 and U7 conduct); the LDO's `EN` pin, which comes straight from FFC pin 6 and has the same 6.5 V limit; the first 1.5 µs of a fast edge, left to C28. **Consequences:** the carrier's 5 V rail must stay below 5.4 V at the connector or the board may switch off; 0.1–0.2 V less headroom at 0.5 A; the switch draws 24 µA typical, 35 µA maximum, from 5 V even with `EN` low. To check at bring-up: the trip voltage, and a hot-plug with a scope on `+5V` |
| **Absolute sign of the magnetometer axes not settled by PNI's documents** | A wrong sign on all three axes: the solver refuses the triads, or the azimuth is 180° out | Handedness is fixed by the layout (Y coils corrected 2026-12-20). Sign check on the first board before any calibration (README, "Magnetometer coil polarity"); if all three axes are inverted the fix is a sign in firmware |
| **SPI contention in the ROM bootloader** | U13 selected while the MCU drives MISO, if the bootloader's SPI2 slave drives it | R41 pulls `CS_ACC1` up. `CS_ACC2` and `CS_GYRO` rely on internal pull-ups; the gyro is out of reset until the firmware runs. Probable, not proven; watch the supply current in DFU mode at bring-up |
| **Vias under the MagI2C die pad** (U2, U4, U6) | A `+3V3` or `CS_MAGn` via ring touching the exposed die pad: a triad that does not answer, or a `+3V3` fault | Layout kept, by decision. The fabrication order must ask for these vias filled and capped with solder mask over them; check the fab's confirmation, and look for it first if a triad is dead at bring-up |
| **A project footprint that does not match its part** | Open joints or a respin | The SCA3300 land pattern was wrong until 2026-12-21 and had passed every check then listed. On 2026-12-21 every footprint on the board except the LED, the chip passives and the Pt1000 was compared with its package drawing by an independent pass and matched (Phase 3). The comparison with the parts in hand before ordering is still owed |
| **Pt1000 pad stack unconfirmed** | A magnetic part 1.4 mm from each Sen-Z coil | Ask IST; fallback part named in Sourcing. The land pattern is settled (dedicated footprint from IST's drawing, 2026-12-21); check it against the first parts received |
| **Murata / PNI lead times** | Schedule | Order early, order spares |
| **Scope creep into a full instrument** | Project never finishes | **Module is the deliverable.** Carrier and laser stay out of scope |

---

## Possible carrier roles

The sensor head is identical in all of these — none require Rev A changes, so none are
foreclosed by building the module first.

1. **DistoX-style paperless instrument** — own carrier with BLE, screen, buttons, laser.
   Most work; competes with the Cavway X1 (±0.4° / ±0.2°, RM3100 + SCA3300, IP67, shipping).
2. **Accuracy upgrade for the [Caveatron](https://www.caveatron.com/)** — open-source
   real-time centerline + lidar sweep instrument (compass <1°, clino <0.5°). Attinav's
   sensors are 5–10× better. Open module into an open project; far less work.
3. **Absolute attitude aid for a DIY lidar SLAM rig** — Livox MID-360 + GLIM/Voxel-SLAM.
   Orientation drift is SLAM's dominant error, and no cave rig has a drift-free absolute
   heading reference. **The 3× gradiometer is the enabling piece**: it tells the SLAM when
   the magnetic heading is trustworthy, so disturbed readings can be rejected. Arguably
   the most novel option.

**Why this project is worth doing** (recorded so the motivation does not drift):
gradiometric *measurement* of nearby iron rather than mere detection (paired with IGRF
magnitude and dip checks for distant anomalies, which gradiometry cannot see); open hardware resilience
in an ecosystem that is one person deep twice over (DistoX2 discontinued, Cavway X1 a
single developer); and temperature-compensated calibration, which appears unexploited
commercially. Raw accuracy is the *weakest* justification — the instrument stops being
the limiting factor somewhere around 0.2–0.3°.
