# UltrasonicDeeper hardware specification

What the float hardware is today and what the next float must be.

- **Baseline: `hardcore-sonar` 0.4** is the last working board (owner, Dec 2026). Every new board starts from it. Its EasyEDA export is stored in [`pcb/hardcore-sonar-0.4/`](pcb/hardcore-sonar-0.4/).
- **Next generation: TUSS4470 instead of PGA460** (decided Dec 2026), now in the schematic of the 0.5 board; requirements in §7. The PGA-460 prototype (§4) is kept for reference. Part numbers and GPIO pins are taken from the EasyEDA sources (BOM and schematic netlist, read 18 Dec 2026) and from `firmware/`. Anything not read from a source is marked *(guess)* or *(to verify)*.

Back to the knowledge base: [README](../README.md).

**Contents:** [Boards at a glance](#1-boards-at-a-glance) · [hardcore-sonar 0.4 and 0.5](#2-hardcore-sonar-04-and-05) · [Firmware pin map](#3-firmware-pin-map-vs-boards) · [PGA-460 prototype](#4-pga-460-prototype-board) · [Sensors](#5-sensors-and-transducers) · [Enclosure](#6-enclosure-constraints) · [Goal hardware](#7-goal-hardware-next-generation-05--tuss4470) · [Findings to fix](#8-findings-to-check-before-the-next-board)

---

## 1. Boards at a glance

| Board (EasyEDA project) | Last edit | MCU | Ranging | Power | Status |
|---|---|---|---|---|---|
| `sonar` | Jan 2023 (Gerbers Nov 2021) | WEMOS D1 mini Pro → XIAO ESP32-C3 module | JSN-SR04T-2.0, DS18B20 | 18650, IRLML MOSFETs | Gerbers in `hardware/pcb/` |
| `sonar ESP32C#` v1–2.1 | Aug 2023 | XIAO ESP32-C3 / ESP32-C3-MINI-1U | JSN-SR04T | MAX40200 ideal diode, AUIRF7343Q | Designed |
| `hardcore-sonar` 0.2–0.3 | Apr 2024 | ESP32-C3-MINI-1U-H4 | JSN-SR04T | TPS63001, TP4056, BQ51050B Qi | Designed |
| **`hardcore-sonar-0.4`** | 8 Apr 2024 | **ESP32-C3-WROOM-02U-N4** | JSN-SR04T on CN2 | TPS63001 + BQ51050B Qi | **Baseline, last working board**; see §2 |
| **`PGA-460 prototype`** | 3 Nov 2024 | external ESP32-C3 over UART | **PGA460TPWRQ1 + MA58MF14-7N** | external VCC (≥ 6 V) | Prototype: UART works, no depth in water yet. Basis for the next generation |

The owner remembers 0.4 as the latest working version, so it is the baseline.

---

## 2. hardcore-sonar 0.4 and 0.5

- **0.4** ([details](pcb/hardcore-sonar-0.4/proposal.md)): the last working float board (Apr 2024). It has an ESP32-C3-WROOM-02U, a JSN-SR04T, Qi charging and touch wake, was hand-soldered and worked in water, and is the baseline for every new board.
- **0.5** ([details](pcb/hardcore-sonar-0.5/proposal.md)): the same power and charging circuit with 0603 and free JLCPCB parts, so JLCPCB can assemble it, plus an ATGM336H-6N-74 GPS module and a TUSS4470 sonar chip instead of the JSN-SR04T (10 fee parts in total). The battery is measured on GPIO1 instead of GPIO5. It needs new firmware; the JSN firmware must not be flashed on it. Still a draft: the sonar, GPS and battery changes are in the schematic only, and the PCB and order files must be updated before ordering.

---

## 3. Firmware pin map vs boards

`firmware/micropython/pins.py` and `sonicSensorA19.py` match **hardcore-sonar 0.4** pin for pin (latch GPIO0, TRIG 3, ECHO 4, ADC 5, LEDs 10/6/7). They do **not** match 0.5, whose pins are in [§7](#gpio-plan-as-in-the-05-schematic). The README heading "XIAO ESP32-C3" for that table is therefore misleading: the XIAO does not break out GPIO0.

| Function | Firmware GPIO | hardcore-sonar 0.4 | Note |
|---|---|---|---|
| TRIG / ECHO | 3 / 4 | 3 / 4 ✅ | |
| Battery ADC | 5 | 5 ✅ | ÷2 divider, factor 0.9237. The 0.5 schematic uses GPIO1 instead (F3) |
| LED blue / green / red | 10 / 6 / 7 | 10 / 6 / 7 ✅ | |
| Power latch `D0` | 0 | 0 ✅ | |
| DS18B20 OneWire | 0 | — ❌ | **Same pin as the latch**, and 0.4 has no DS18B20. Expect `temperature: -273` |
| GPS / PGA460 UART1 TX / RX | 21 / 20 | 21 / 20 not connected | UART used only on bench wiring. On 0.5 it goes to the GPS module |

XIAO ESP32-C3 label → GPIO, for bench builds: D0 = 2, D1 = 3, D2 = 4, D3 = 5, D4 = 6, D5 = 7, D6 = 21 (TX), D7 = 20 (RX), D8 = 8, D9 = 9, D10 = 10 *(from Seeed pinout, to verify)*.

---

## 4. PGA-460 prototype board

Daughter board that turns a Murata 58 kHz transducer into a real sonar front end, driven from an ESP32-C3 over UART.

### Bill of materials

| Ref | Part | Role |
|---|---|---|
| U1 | TI **PGA460TPWRQ1** (TSSOP-16) | Ultrasonic driver + echo signal processor |
| T1 | Würth **750317161** (EP5, 6-pin) | Step-up transformer: OUTA / OUTB → pins 3 / 1, centre tap pin 2, secondary pin 4–6 |
| TRANSIVER | Murata **MA58MF14-7N** on HY2.0-2P | 58 kHz transducer |
| D1 | CD4148WP | Series reverse-polarity diode VCC → VPWR |
| D2 | CD1206-B2100 (Schottky) | Clamp GND → VPWR |
| C5 | 100 µF electrolytic, through-hole | Burst energy reservoir on the transformer centre tap (via R2 100 Ω) |
| R3, C1 | 3.9 kΩ, 3.9 nF | Damping / tuning across the transducer |
| R4, C7, C8 | 100 Ω, 330 pF, 33 nF | Receive path to INP / INN |
| C2, C6, C30 | 100 nF | AVDD, IOREG, VPWR decoupling |
| INPUT | HY2.0-2P | 1 = VCC, 2 = GND |
| U2 | HY2.0-4P | MCU connector (below) |

### PGA460 pin use

| PGA460 pin | Net |
|---|---|
| VPWR | VCC through D1, C30 100 nF |
| OUTA / OUTB | T1 pins 3 / 1 (transformer-driven mode) |
| INP / INN | via C7 330 pF + R4 from transducer / via C8 33 nF to GND |
| TXD → U2.RX, RXD ← U2.TX | UART to the ESP32-C3 |
| SCLK | U2 "SCL" (USART synchronous clock, unused in UART mode) |
| IO | R5 100 Ω → U2 "IO" (one-wire TCI interface, unused) |
| AVDD, IOREG | 100 nF each |
| DECPL, TEST | not connected |

### MCU connector U2 (HY2.0-4P)

| Pin | Signal | ESP32-C3 (firmware) |
|---|---|---|
| SCL | PGA460 SCLK | — |
| TX | → PGA460 RXD | GPIO21 (UART1 TX) |
| RX | ← PGA460 TXD | GPIO20 (UART1 RX) |
| IO | PGA460 IO via 100 Ω | — |

There is **no GND pin** on this connector. Ground reaches the MCU only through the INPUT connector's shared supply.

UART settings used: 115200 baud, 8 data bits, no parity, **2 stop bits** (`firmware/pga460/main.py`).

---

## 5. Sensors and transducers

| Part | Type | Frequency | Supply | Interface | Notes |
|---|---|---|---|---|---|
| JSN-SR04T-2.0 ("A19") | Waterproof car-parking module | 40 kHz *(datasheet, to verify)* | 3.0–5.5 V *(to verify)* | TRIG / ECHO pulse | Time of flight only; 0–37 m accepted by firmware |
| Murata MA58MF14-7N | Open/closed-type ultrasonic transducer | 58 kHz | driven by PGA460 via T1 | analogue | Aim: narrow beam + echo envelope |
| DS18B20 | Water temperature | — | 3.3 V | OneWire | On older boards only |
| u-blox SAM-M10Q | GNSS with patch antenna | — | 3.3 V | UART (or I²C) | Drawn on 0.4, never wired; replaced on 0.5 |
| ZHONGKEWEI ATGM336H-6N-74 | GNSS, external active antenna on U.FL | — | 2.7–3.6 V | UART, 115200 baud | On 0.5 (schematic) |

Depth math and filtering are in the README section "Sensors & depth measurement".

---

## 6. Enclosure constraints

| Constraint | Value | Source |
|---|---|---|
| Body | Spherical float Ø70 mm (Fusion "Deeper", Apr 2024), bounding box 74.5 × 70 × 61 mm with tether loop | `hardware/enclosure/fusion/` |
| PCB envelope | Ø65 mm circle (cross-shaped board) | hardcore-sonar 0.4 outline |
| Wall under Qi coil | 1.25 mm, so Qi works through it | README |
| Transducer | Flat opening at the bottom | Fusion model |
| Sealing | No connectors through the wall: Qi charging, touch button through plastic | Design decision |

---

## 7. Goal hardware (next generation: 0.5 + TUSS4470)

The next sonar board is `hardcore-sonar` 0.5 with a TI **TUSS4470** sonar front end on board. It replaces the PGA460 plan (decision: README, Dec 2026). The circuit is in the [0.5 schematic](pcb/hardcore-sonar-0.5/design.md#sonar), drawn from TI's datasheet for a 1-cell battery and an ESP32-C3, and compared with the [Open Echo](https://github.com/Neumi/open_echo) shield v3.2 (commit `870501d`). Nothing here is tested yet. *(proposal)* and *(estimate)* mark what is not from a source.

### Requirements

| # | Requirement | Target | How to check |
|---|---|---|---|
| H1 | Echo processing, not only time of flight | Full echo envelope + depth, ≥ 10 readings/s *(proposal)* | Lake vs. a weighted line |
| H2 | Light enough to cast with a feeder rod | **≤ 60 g** total, Ø ≤ 70 mm *(proposal, owner to confirm)* | Kitchen scale |
| H3 | Runtime | **≥ 8 h** continuous streaming | Bench discharge log |
| H4 | Battery logged | Battery voltage in every reading (already in stream) | App history |
| H5 | GPS on board | ATGM336H-6N-74 on GPIO20/21, in the 0.5 schematic (owner, Dec 2026). The Rust firmware sends the position; using it in the app is a separate change | Fix time |
| H6 | Switches on in water | Water-contact or capacitive wake *(idea, not checked)* | Dunk test |
| H8 | Shallowest depth | **0.5–1 m** (owner, Dec 2026) | Tank or pier, vs. a tape |
| H7 | Sealed, wireless charging | Qi, no openings; IP67-style | Submersion test |

### Sonar circuit rules

| # | Rule | Why |
|---|---|---|
| S1 | **200 kHz water transducer** (owner, Dec 2026; dual-band wanted later if a small one exists). Chosen: LH-SS200-02A, the "Cheap Bathymetry" type (owner, 25 Dec 2026); not ordered yet, see the options below. Frequency sets the filter capacitors: 200 kHz = CFLT 3.3 nF + CINN 22 nF; 40 kHz = 15 nF + 100 nF (Open Echo values) | Wrong values give weak, noisy echoes. 0.5 has a second, empty footprint in parallel for each (C33, C35) |
| S2 | **Boost `+PWR` to about 22 V, not 34 V.** LM2733X (C80169), R35 220 kΩ, R36 13 kΩ → 22.05 V | From a 3.0 V cell, 34 V needs about 91 % duty cycle; the LM2733X only guarantees 87 %. 22 V needs about 87 % without losses, about 89-90 % with them *(estimate)*, so it may sag on an almost empty battery. Open Echo's > 50 m tests ran at 15–20 V |
| S3 | **Use the TUSS4470's internal VDRV regulator (5–20 V).** Leave out Open Echo's J2 / R5 / D1 path, and J1 / J8 | VPWR must stay above VDRV + 0.3 V; drive voltage is then set in software. The chip forgets it at power-off, so the firmware stores the value in ESP32 flash and writes register 0x16 (VDRV_CTRL, 5 V + n) at every start |
| S4 | VDRV reservoir 2 × 10 µF 50 V (they lose much of their capacity at 20 V); VPWR 1 µF + 100 nF close to the pin | Burst energy |
| S5 | **VDD = 3.3 V through a ferrite bead** (600 Ω at 100 MHz, 0603, C1002) with filter capacitors 1 µF + 100 nF + 10 nF at the pin (owner, Dec 2026) | VDD range is 3.1–5.5 V. TI recommends an LDO and says a noisy VDD raises the noise floor. Our 3.3 V comes from a switching TPS63000, and the cell is too low to feed a 3.3 V LDO |
| S6 | **VOUT → 10 kΩ / 33 kΩ divider → GPIO3** (owner, Dec 2026) | VOUT is taken to swing to 3.3 V, the C3's ADC measures to 2.5 V. Only the very strongest echoes are cut flat. ADC1 is GPIO0–4 only |
| S7 | INP from OUTA through 200 Ω (2 × 100 Ω, C17901) + 330 pF 50 V C0G (C1664) | Sees the full transmit voltage |
| S8 | Transducer socket `SONAR`, JST PH with 4 pins: S+, SH, SH, S− (SH = shield). Replaces CN2 | Up to 40 V peak-to-peak across it; both signal wires are driven, neither is ground |
| S9 | Transducer ground (SGND, CFLT, CINN, shield) as its own area, joined to GND at one point | TI layout guideline; 0.5 uses a 0 Ω link (R44), like Open Echo |
| S10 | Keep INP / INN / VOUT short and away from SPI, IO2, both switching converters and the U.FL antenna | The input detects microvolts |

### Transducer options

Beam = calculated -3 dB full angle at 200 kHz in water (1482 m/s) for the active face; spot = width on the bottom at 5 m.

| Active face | Beam | Spot at 5 m | Fit in the Fusion "Deeper" body |
|---|---|---|---|
| 16 mm | 28° | 2.5 m | Fits today |
| 22 mm | 20° | 1.8 m | Matches today's bottom recess (Ø22.2 mm, measured from `Deeper.stl`) |
| 30 mm | 15° | 1.3 m | Needs a new bottom; the inner floor is flat to Ø32.6 mm |
| 40 mm and up | 11° or less | 1.0 m | Too big, and a narrow beam swings off the bottom when the float rocks |

| Part | Bands | Beam | Weight | Note |
|---|---|---|---|---|
| Deep Minds BBDM-200K-UW | 200 kHz | 14° | 30 g | Ø42 × 31 mm ([datasheet](https://pdf.directindustry.com/pdf/deep-minds-ultrasonic/bbdm-200k-uw/4621584-1159029.html)). 1500 pF in its table, about 3200 pF in its measurement. 30 g looks low for this size *(estimate)*. Price, maximum voltage and minimum depth not published. May be the same product as the LH-SS200-02A *(guess)* |
| Piezo Hannas PHW-200/1M | 200 kHz + 1 MHz | 27° / 7.5° | 135 g with 2 m cable | 0.6–120 m / 0.05–3 m. Size and price: ask |
| Pro-Wave 200LM450 | 200 kHz | 20° | not listed | Ø47.5 mm, too wide |
| Yujie HJ-200KH-P | 200 kHz | 13° | 400 g | Ø27 mm element; housing too heavy |
| **LH-SS200-02A** (Wuxi Lianhui), chosen; "Cheap Bathymetry" in the Open Echo list | 200 ± 4 kHz | 14° | not listed | [Listing](https://www.alibaba.com/product-detail/Range-customization-lakes-river-surveys-no_1600829423846.html): 1500 pF ± 15 %, ABS, 6 m cable, 1,285 UAH for one (Dec 2026). Open Echo: > 30 m in water. No datasheet found; size, weight, maximum voltage, minimum depth and IP rating not listed: ask. Probably Ø42 × 31 mm like the BBDM-200K-UW *(unconfirmed)*, too big for today's case |
| Bare piezo disc, sealed in epoxy by us | 200 kHz | by diameter | ~29 g for Ø22 × 10 mm *(calculated)* | Cheapest, but needs experiments |
| 40 or 50 + 200 kHz types | dual | 5–9° at 200 kHz | 750–1200 g with cable, or Ø65 mm | Boat size, too big |

Benchmark: Deeper PRO+ is 65 mm, 100 g, 290 kHz at 15° plus 90 kHz at 55°, 0.5–80 m.

Dual band also costs board parts: the filter capacitors must be switched between bands. The spare S1 footprints allow a different single band, not switching.

**Only simple soldering at home** (owner, 24 Dec 2026): wires and through-hole sockets are fine, small surface-mount parts are not. This applies to the whole sonar board:
- Battery, Qi coil, temperature probe and transducer plug into JST PH 2.0 mm through-hole sockets (`BATTERY`, `QI`, `TEMP`, `SONAR`), which the owner solders. This saves about $3 per socket type and order. Buy sockets and leads as a set, and the battery with leads already on it.
- The battery and coil plugs fit each other's socket, and up to 40 V is on `S+` and `S−` while pinging: see the [warnings](pcb/hardcore-sonar-0.5/design.md#sockets).
- GPS is a module fitted by JLCPCB (ATGM336H-6N-74); its antenna plugs in.
- No 40 kHz test is planned, so there are no jumpers for it.
- A bare piezo disc needs soldering and potting, so it is a last resort.

### GPIO plan (as in the 0.5 schematic)

| GPIO | 0.5 before the TUSS4470 | With TUSS4470 | Note |
|---|---|---|---|
| 0 | Power latch | Power latch | unchanged |
| 1 | Battery ADC (schematic only) | Battery ADC | Moved off GPIO5: ADC2 is not reliable on the C3 (F3) |
| 2 | tied to GPIO8 | **IO2** (burst clock) | Split from GPIO8. 10 kΩ pull-up suits both: strap high, IO2 idles high |
| 3 | TRIG | **VOUT** (ADC1) | JSN-SR04T removed |
| 4 | ECHO | DS18B20 | Own pin at last (F2) |
| 5 | free | SPI SDO → MCU | |
| 6 | LED green | SPI SCLK | |
| 7 | LED red | SPI SDI ← MCU | |
| 8 | strap | **SPI NCS** | 10 kΩ pull-up suits both: strap high, chip deselected |
| 9 | BOOT | BOOT | unchanged |
| 10 | LED white | One status LED, red (D3) | Three LEDs drop to one |
| 18 / 19 | USB | USB | unchanged |
| 20 / 21 | GPS (UART) | GPS (UART) | unchanged |

Only IO2 is needed for the burst if the chip runs in IO_MODE 3; IO1 is tied to VDD. OUT3 and OUT4 go to test pads. The boost enable is tied to the boost input (`+PWR`), so the boost is on whenever the board is on.

### Added parts (stock at JLCPCB, 24 Dec 2026)

| Part | LCSC | Stock | Type |
|---|---|---|---|
| TUSS4470TRTJR, QFN-20 4 × 4 mm | C1855776 | 642 | Extended |
| LM2733XMFX boost, SOT-23-5 | C80169 | 8,414 | Extended |
| 10 µH 1.3 A shielded inductor | C16218 | 1,380 | Extended |
| B5819W Schottky, 40 V 1 A (boost diode) | C8598 | in stock | no fee |
| 10 µF 50 V 1206, 4 pieces (boost output, VDRV) | C13585 | in stock | no fee |

All other added parts are free of the fee too; the full list is in the [0.5 design](pcb/hardcore-sonar-0.5/design.md#sonar). The three Extended parts bring 0.5 to 10 fee parts, about $30 per order. U9's stock fell from 3,704 to 642 in three days: check it again right before ordering.

Removed from 0.5: JSN-SR04T connector CN2, LEDs D6 and D7 with R21 and R23. D3 moves from GPIO7 to GPIO10.

**Space:** on the Open Echo board the TUSS4470 part spans about 13 × 14 mm and the boost about 11 × 10 mm. The CN2 corner and the centre of 0.5 give part of that; the rest needs moving parts or using the bottom side *(estimate, check in KiCad)*.

### Firmware needs

- Sample VOUT with the C3's DMA ADC at up to 83,333 samples/s: 12 µs per sample, about 0.9 cm of water.
- MicroPython 1.20 has no driver for this. Decided Dec 2026: Rust with `esp-idf-hal` / `esp-idf-svc` (`AdcContDriver`).
- Read the battery between pings, because it shares ADC1.
- Sending the echo to the app extends the JSON contract: firmware, Android and cloud change together.

### Before the PCB is ordered

1. Transducer chosen: frequency, diameter, weight, capacitance, maximum voltage.
2. **Licence:** the Open Echo repo has no licence file, so its files can't be assumed free to copy. Done: the circuit is drawn from TI's TUSS4470 datasheet.
3. Test pads for VPWR, VDRV, VOUT, VDD, IO2, OUT3 and OUT4. Done in the schematic (TP1–TP7).
4. PCB layout of the sonar circuit and sockets, then DRC clean. The electrical check (ERC) shows 0 errors for the whole drawing.

### Power budget (estimate, nothing measured)

| Load | Average current at 3.3 V |
|---|---|
| ESP32-C3 as Wi-Fi AP, one client streaming | 80–100 mA *(guess from typical C3 figures)* |
| TUSS4470 + boost + bursts, ~10 Hz | 15–40 mA *(guess)* |
| GPS: ATGM336H-6N-74 + active antenna | ~52 mA *(datasheets: 42 mA + about 10 mA)* |
| LED, regulators, losses | ~10 mA |
| **Total** | **~157–202 mA** |

Eight hours needs roughly 1250–1600 mAh at the cell. Measure the real current on 0.4 or 0.5 before choosing it.

### Block diagram

```
Qi coil ─► BQ51050B ─► 1-cell LiPo ─► power switch (touch + GPIO hold) ─► +PWR
                                                                           │
              ┌──────────────────────────────┬─────────────────────────────┤
              ▼                              ▼                             ▼
        TPS63000 3.3 V               LM2733X boost 22 V            battery ADC ÷2 (GPIO1)
         │         │ ferrite                 │ VPWR
     ESP32-C3      └────────► VDD ─► TUSS4470 ◄┘
         │  SPI + IO2 ──────────────►  │   │ OUTA / OUTB
         └◄── VOUT (ADC, GPIO3) ───────┘   └──► 200 kHz transducer
```

---

## 8. Findings to check before the next board

From reading the schematics; none are tested on hardware.

| # | Finding | Board | Why it matters |
|---|---|---|---|
| F1 | SAM-M10Q is in the schematic with no wires and is missing from the PCB; the built board has no GPS | 0.4 | Solved in 0.5 with an ATGM336H-6N-74; routed, not built yet |
| F2 | DS18B20 data shares GPIO0 with the power latch | firmware vs 0.4 | It works in practice, probably because OneWire low pulses (< 1 ms) are too short to switch the power FET off *(guess)*. Give it its own pin on the next board. Firmware also never reads it: issue [#54](https://github.com/AlexGolovko/UltrasonicDeeper/issues/54) |
| F3 | Battery ADC is on GPIO5, which is ADC2 on the ESP32-C3. Espressif no longer supports ADC2 on the C3, because its results are unstable (ESP-IDF docs). Moved to GPIO1 in the 0.5 schematic; firmware supports it with `BATTERY = 1` in `pins.py` (not tested); 0.5 layout still to do | 0.4, firmware | Possible cause of the battery quirk in issue #48 *(guess)* |
| F4 | GPIO2 and GPIO8 share one net and one 10 kΩ pull-up | 0.4 | Fine as straps, but neither pin can be used on its own |
| F5 | PGA460 MCU connector has no GND | PGA-460 | Bench UART faults if grounds are separate |
| F6 | PGA460 VPWR fed through a 1N4148-class diode (D1) | PGA-460 | Drops ~0.7 V and limits current; check against burst current |
| F7 | PGA460 DECPL and TEST pins left open | PGA-460 | Compare with TI's reference schematic *(to verify)* |
| F8 | R3 / C1 (3.9 kΩ / 3.9 nF) tuning not matched to the MA58MF14-7N capacitance yet *(to verify)* | PGA-460 | Wrong tuning gives weak or ringing echoes, a likely reason for "no depth in water" *(guess)* |
| F9 | 7 copper tracks run 0.16 mm from the board edge (KiCad DRC) | 0.4 | Below the usual 0.3 mm fab recommendation; risk of exposed copper when the board is milled out |
| F10 | RGB LED D3 pads have a 0.06 mm annular ring (KiCad DRC) | 0.4 (gone in 0.5) | Below JLCPCB's minimum; drill can break out of the pad |
| F11 | U7 AUIRF7343Q uses only one of the two drain pins per FET (pins 5 and 7 are unconnected) | 0.4 (gone in 0.5) | Works, since both pins are tied inside the package, but halves the current path. Connect both on the next board |

### Tech debt: battery safety

Known gaps in 0.4 and 0.5 (TD2 only in 0.4), put off by the owner (Dec 2026). From schematics and datasheets, not tested on hardware.

| # | Gap | Risk | Cheap fix |
|---|---|---|---|
| TD1 | No low-battery cutoff. U3 runs down to about 1.7 V, the firmware never switches off on low battery, and the planned LiPo probably has no protection circuit | Over-discharge ruins the cell; a cell without protection also has nothing to stop a short circuit | Buy the cell with a protection board (PCM), and switch the float off in firmware after several readings below about 3.3 V. For bare cells: DW01 (C351410, Extended, about $3 per order) + 2 × AO3400A on the board. Firmware alone does not stop a short circuit |
| TD2 | No battery temperature check while charging. R31 is a fixed 10 kΩ on U8's TS/CTRL pin, so the charger always sees about 25 °C | Charging a lithium cell below 0 °C can damage it | **0.5: solved** with wire holes for the sensor ([details](pcb/hardcore-sonar-0.5/design.md#battery-temperature-sensor)); not tested. **0.4:** remove R31 and solder a wired 10 kΩ NTC thermistor (B = 3380) to its pads, taped to the cell. Charging then stops below about 0 °C and above about 60 °C *(calculated from the BQ51050B thresholds)*. No JLCPCB fee |
