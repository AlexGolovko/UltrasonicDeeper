# UltrasonicDeeper hardware specification

What the float hardware is today and what the next float must be.

- **Baseline: `hardcore-sonar` 0.4** is the last working board (owner, Dec 2026). Every new board starts from it. Its EasyEDA export is stored in [`pcb/hardcore-sonar-0.4/`](pcb/hardcore-sonar-0.4/).
- **Next generation: 0.4 + PGA460.** The PGA-460 prototype proved the UART link; the next board takes that front end further and puts it on the float (see §7). Part numbers and GPIO pins are taken from the EasyEDA sources (BOM and schematic netlist, read 18 Dec 2026) and from `firmware/`. Anything not read from a source is marked *(guess)* or *(to verify)*.

Back to the knowledge base: [README](../README.md).

**Contents:** [Boards at a glance](#1-boards-at-a-glance) · [hardcore-sonar 0.4](#2-hardcore-sonar-04-newest-float-board) · [Firmware pin map](#3-firmware-pin-map-vs-boards) · [PGA-460 prototype](#4-pga-460-prototype-board) · [Sensors](#5-sensors-and-transducers) · [Enclosure](#6-enclosure-constraints) · [Goal hardware](#7-goal-hardware-next-float) · [Findings to fix](#8-findings-to-check-before-the-next-board)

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

## 2. hardcore-sonar 0.4 (baseline, last working board)

### Board

| Property | Value | Source |
|---|---|---|
| Size | 65 × 65 mm (EasyEDA Gerber dialog) | Gerber export |
| Shape | **Cross ("plus") shape** inside a Ø65 mm circle: two 28.0 mm wide arms, 58.7 mm tip to tip, arm ends rounded to R32.5 mm | PCB outline |
| Layers | 2 (top + bottom copper) | PCB |
| Passives | All 1206 (hand-solderable) | BOM |

![hardcore-sonar 0.4 PCB, top view](pcb/hardcore-sonar-0.4/pcb-render.png)

Exported files in [`pcb/hardcore-sonar-0.4/`](pcb/hardcore-sonar-0.4/): `schematic.json` and `pcb.json` (EasyEDA Standard source, re-importable via File → Open → EasyEDA Source), `bom.csv`, `gerber.zip`, `pcb-render.png`.

### As built (owner, Dec 2026)

| Item | What was used |
|---|---|
| Manufacturing | Bare PCB from JLCPCB, parts soldered by hand. Worked in water. (Owner: no more hand assembly for the next board.) |
| Battery | Single LiPo pouch, about 30 × 40 mm ("3040" size, capacity not recorded), on `BAT` |
| Qi coil | Receiver coil taken from a cheap phone Qi charger, on `QI` |
| Antenna | External U.FL antenna glued to the inside top of the case, next to the Qi coil |
| Ultrasonic sensor | JSN-SR04T, probably v2.0; works reliably from the 3.0–4.2 V battery rail |
| Touch | Works through the printed wall |
| GPS | Not fitted |
| DS18B20 | Fitted by hand. Most likely: VDD on the `3.3v` test pad next to C3 (close to `BOOT`), GND from `BOOT` pin 2 or a GND via, data on a GPIO0 via *(guess from the PCB, check the real board)* |

Test pads on the PCB (from `pcb.json`): `+3.3V` next to C3, `+PWR` on the left arm, `TX` / `RX` next to U2, `VBAT` next to `BAT`, `VTOUCH` near U5.

On the PCB, H1 pin 1 is on the `+PWR` net, so USB 5 V goes straight onto the switched rail (and to CN2 pin 4). The Q6 ideal diode stops it from back-feeding the battery.

The cross shape is probably the "christ pcb" (хрест = cross) that the enclosure notes from Oct 2023 mention *(guess)*.

### Bill of materials (active parts and connectors)

| Ref | Part | Package | Role |
|---|---|---|---|
| U2 | Espressif **ESP32-C3-WROOM-02U-N4** (4 MB flash, U.FL antenna connector) | module 18 × 14.3 mm | MCU, Wi-Fi AP |
| U3 | TI **TPS63001DRCR** + L1 2.2 µH (CMP321609UD2R2MT) | VSON-10 | Buck-boost, battery or USB → **3.3 V** |
| U8 | TI **BQ51050BRHLR** | QFN-20 | Qi receiver **and** Li-ion charger (4.2 V) in one chip; coil on header `QI` |
| U7 | Infineon **AUIRF7343Q** (BOM line: IRF7343TRPBF) | SOIC-8 | Dual N + P MOSFET: **soft power switch** (see below) |
| U5 | Tontek **TTP233H-BA6** | SOT-23-6 | Capacitive touch button; touch pad on net `PAD`, C13 0–50 pF (DNP) sets sensitivity |
| Q6 | **IRLML2244TRPBF** (P-MOSFET) | SOT-23 | Battery reverse-current / ideal-diode path, with Q5 + Q7 |
| Q5, Q7 | **2N3906** (PNP) | SOT-23 | Current mirror that drives Q6 gate *(function inferred from topology)* |
| U1 | u-blox **SAM-M10Q** GPS (patch antenna on module) | LCC-20 15.5 × 15.5 mm | **In schematic, but no pin is wired and it is not placed on the PCB** |
| D3 | RGB LED, common cathode, through-hole | — | Status LED |
| CH1, CH2 | LTST-C150KRKT red 1206 | — | CH1: touch output, CH2: Qi charging (`CHG#`) |
| D2, D4 | CD4148WP | 1206 | OR-ing of touch output and GPIO hold line |
| CN2 | HY2.0-4P (WAFER-HY2.0-4PWB) | SMD | Sensor connector |
| H1 | 1 × 4 header 2.54 mm | — | USB programming header |
| BAT, QI, BOOT, RESET | 1 × 2 headers 2.54 mm | — | Battery, Qi coil, boot and reset jumpers |

### Power path

```
Qi coil ─► U8 BQ51050B (rectifier + 4.2 V charger) ─► vbat ─► Q6/Q5/Q7 ideal diode ─► vtouch
                                                                                         │
                                   TTP233H touch ─► D4 ─┐                                 ▼
                                   ESP GPIO0  ───► D2 ─┴► "touch" ─► U7 N-FET ─► U7 P-FET (high-side switch)
                                                                                         │
                                                                                         ▼
                                                             +pwr ─► U3 TPS63001 ─► +3.3 V ─► ESP32-C3
                                                               └──► CN2 pin 4 (sensor power)
                                                               └──► R11/R19 divider ─► GPIO5 (battery ADC)
USB 5 V (H1 pin 1, "vusb") ─────────────────────────────────────► U3 VIN (also feeds the 3.3 V rail)
```

How it switches on and off:
1. Touching the pad makes TTP233H drive "touch" high through D4. U7's N-channel FET pulls the P-channel gate low and the board powers up.
2. Firmware drives **GPIO0** high, which holds "touch" high through D2 after the finger is gone (power latch).
3. `switcher.py` pulls GPIO0 low after ~10 min with no client; the P-FET opens and the board turns itself off.

This answers README open question 4: the AUIRF7343Q is the main power switch.

Single Li-ion cell (one `BAT` header). The 2 × 18650 pack in the README belongs to the older module-based float.

### ESP32-C3 GPIO allocation (from netlist)

| GPIO | Net | Goes to | Function |
|---|---|---|---|
| 0 | `GPIOD0` | D2 → power latch | **Power hold** (high = stay on) |
| 1 | — | not connected | free |
| 2 | `GPIO8/GPIO2` | R12 10 kΩ → 3.3 V | strapping pull-up (tied to GPIO8, see §8) |
| 3 | `GPIO3` | CN2 pin 2 | Ultrasonic **TRIG** |
| 4 | `GPIO4` | CN2 pin 1 | Ultrasonic **ECHO** |
| 5 | `GPIO5` | R11 220 kΩ / R19 220 kΩ from +pwr | **Battery ADC**, ÷2 |
| 6 | `GPIO6` | R21 100 Ω → D3 green | LED green |
| 7 | `GPIO7` | R20 100 Ω → D3 red | LED red |
| 8 | `GPIO8/GPIO2` | R12 10 kΩ → 3.3 V | strapping pull-up |
| 9 | `GPIO9` | `BOOT` jumper to GND, C7 10 pF | Boot mode strap |
| 10 | `GPIO10` | R23 100 Ω → D3 blue | LED blue |
| 18 / 19 | `GPIO18` / `GPIO19` | H1 pins 2 / 3 | Native USB D− / D+ (flashing, console) |
| 20 / 21 | `RX` / `TX` | labels only, not connected | free UART0 (meant for GPS, not wired) |
| EN | `CHIP_EN` | R22 10 kΩ pull-up, C10 1 µF, `RESET` jumper | Reset |

### Connectors

| Connector | Pin 1 | Pin 2 | Pin 3 | Pin 4 |
|---|---|---|---|---|
| CN2 (HY2.0-4P, sensor) | GPIO4 ECHO | GPIO3 TRIG | GND | +pwr (battery voltage, 3.0–4.2 V) |
| H1 (2.54 mm, USB) | USB 5 V (`+PWR` on the PCB) | GPIO18 D− | GPIO19 D+ | GND |

---

## 3. Firmware pin map vs boards

`firmware/micropython/pins.py` and `sonicSensorA19.py` match **hardcore-sonar 0.4** pin for pin (latch GPIO0, TRIG 3, ECHO 4, ADC 5, LEDs 10/6/7). The README heading "XIAO ESP32-C3" for that table is therefore misleading: the XIAO does not break out GPIO0.

| Function | Firmware GPIO | hardcore-sonar 0.4 | Note |
|---|---|---|---|
| TRIG / ECHO | 3 / 4 | 3 / 4 ✅ | |
| Battery ADC | 5 | 5 ✅ | ÷2 divider, factor 0.9237 |
| LED blue / green / red | 10 / 6 / 7 | 10 / 6 / 7 ✅ | |
| Power latch `D0` | 0 | 0 ✅ | |
| DS18B20 OneWire | 0 | — ❌ | **Same pin as the latch**, and 0.4 has no DS18B20. Expect `temperature: -273` |
| GPS / PGA460 UART1 TX / RX | 21 / 20 | 21 / 20 not connected | UART used only on bench wiring |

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
| u-blox SAM-M10Q | GNSS with patch antenna | — | 3.3 V | UART (or I²C) | Planned on 0.4, not wired |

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

## 7. Goal hardware (next generation: 0.4 + PGA460)

The next board is `hardcore-sonar` 0.4 with the PGA460 front end moved on board, taken further than the prototype. Targets come from the owner's vision (Dec 2026). Candidate parts are **proposals**, not decisions.

### Requirements

| # | Requirement | Target | How to check |
|---|---|---|---|
| H1 | Echo processing, not only time of flight | PGA460 echo envelope + depth, ≥ 10 readings/s *(proposal)* | Bench, then lake vs. a weighted line |
| H2 | Light enough to cast with a feeder rod | **≤ 60 g** total, Ø ≤ 70 mm *(proposal, owner to confirm)* | Kitchen scale |
| H3 | Runtime | **≥ 8 h** continuous streaming | Bench discharge log |
| H4 | Battery logged | Battery voltage in every reading (already in stream) | App history |
| H5 | GPS on board | u-blox SAM-M10Q wired to UART0 (GPIO20/21), V_BCKP for fast fix | Fix time, position in stream |
| H6 | Switches on in water | Water-contact or capacitive wake *(idea, not checked)* | Dunk test |
| H7 | Sealed, wireless charging | Qi, no openings; IP67-style | Submersion test |

### Power budget (estimate, nothing measured)

| Load | Average current at 3.3 V |
|---|---|
| ESP32-C3 as Wi-Fi AP, one client streaming | 80–100 mA *(guess from typical C3 figures)* |
| PGA460 + transformer bursts, ~10 Hz | 5–15 mA *(guess)* |
| SAM-M10Q tracking | ~10 mA *(guess)* |
| LEDs, regulators, losses | ~10 mA |
| **Total** | **~110–135 mA → 8 h ≈ 1100 mAh** |

So a single **1200 mAh LiPo pouch** (~22 g) would meet H3 with a small margin, versus ~90 g for the old 2 × 18650. Measure the real current on hardcore-sonar 0.4 before choosing the cell.

### Proposed block diagram

```
Qi coil ─► BQ51050B ─► 1-cell LiPo ─► power switch (touch + water wake + GPIO hold)
                                           │
                     ┌─────────────────────┼─────────────────────┐
                     ▼                     ▼                     ▼
               TPS63001 3.3 V       boost to 6–12 V         battery ADC ÷2
               │      │             (PGA460 VPWR)           (ADC1 pin)
        ESP32-C3   SAM-M10Q               │
        (UART1) ◄──────────────────► PGA460 ─► T1 750317161 ─► MA58MF14-7N
```

Changes from the 0.4 baseline:
1. **A boost rail for the PGA460.** PGA460 VPWR needs 6 V or more *(TI datasheet: 6–28 V, to verify)*, so it cannot run from the 3.0–4.2 V cell directly.
2. **GPS wired** to UART0 with backup supply, antenna area kept clear of copper.
3. **Battery ADC on an ADC1 pin** (GPIO0–4); see §8.
4. A **GND pin** in the PGA460 ↔ MCU connector, or put the PGA460 on the main board.
5. Optional water-wake input OR-ed into the existing "touch" node.

---

## 8. Findings to check before the next board

From reading the schematics; none are tested on hardware.

| # | Finding | Board | Why it matters |
|---|---|---|---|
| F1 | SAM-M10Q is in the schematic with no wires and is missing from the PCB; the built board has no GPS | 0.4 | GPS is still to do on the next board |
| F2 | DS18B20 data shares GPIO0 with the power latch | firmware vs 0.4 | It works in practice, probably because OneWire low pulses (< 1 ms) are too short to switch the power FET off *(guess)*. Give it its own pin on the next board. Firmware also never reads it: issue [#54](https://github.com/AlexGolovko/UltrasonicDeeper/issues/54) |
| F3 | Battery ADC is on GPIO5, which is ADC2 on the ESP32-C3. Espressif advises against ADC2 on the C3 *(to verify)* | 0.4, firmware | Possible cause of the battery quirk in issue #48 *(guess)* |
| F4 | GPIO2 and GPIO8 share one net and one 10 kΩ pull-up | 0.4 | Fine as straps, but neither pin can be used on its own |
| F5 | PGA460 MCU connector has no GND | PGA-460 | Bench UART faults if grounds are separate |
| F6 | PGA460 VPWR fed through a 1N4148-class diode (D1) | PGA-460 | Drops ~0.7 V and limits current; check against burst current |
| F7 | PGA460 DECPL and TEST pins left open | PGA-460 | Compare with TI's reference schematic *(to verify)* |
| F8 | R3 / C1 (3.9 kΩ / 3.9 nF) tuning not matched to the MA58MF14-7N capacitance yet *(to verify)* | PGA-460 | Wrong tuning gives weak or ringing echoes, a likely reason for "no depth in water" *(guess)* |
