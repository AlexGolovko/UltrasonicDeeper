# hardcore-sonar 0.4: design

How the last working float board is built, read from the EasyEDA sources (BOM and netlist, 18 Dec 2026) and the owner's notes. *(guess)* marks anything not read from a source. Goal and status: [proposal.md](proposal.md), [tasks.md](tasks.md).

## Board

| Property | Value | Source |
|---|---|---|
| Size | 65 × 65 mm (EasyEDA Gerber dialog) | Gerber export |
| Shape | **Cross ("plus") shape** inside a Ø65 mm circle: two 28.0 mm wide arms, 58.7 mm tip to tip, arm ends rounded to R32.5 mm | PCB outline |
| Layers | 2 (top + bottom copper) | PCB |
| Passives | All 1206 (hand-solderable) | BOM |

![hardcore-sonar 0.4 PCB, top view](pcb-render.png)

Datasheets of the active parts: [`datasheets/`](datasheets/README.md).

Exported files in this folder: `schematic.json` and `pcb.json` (EasyEDA Standard source, re-importable via File → Open → EasyEDA Source), `bom.csv`, `gerber.zip`, `pcb-render.png`. These are the original 2024 exports: the BOM's LCSC numbers are placeholders, so do not order from these. Use [0.5](../hardcore-sonar-0.5/design.md) once its order files are up to date.

**KiCad version** (converted 18 Dec 2026 with KiCad 9.0.3, the master copy for future work): [`kicad/`](kicad/) holds `hardcore-sonar-0.4.kicad_pro`, `.kicad_sch`, `.kicad_pcb` and `schematic.pdf`. Symbols and footprints are embedded in the files, so no extra libraries are needed. Board rules were set to 0.127 mm clearance and track width (JLCPCB 2-layer) and the copper zones were refilled. Checks after conversion:

- **DRC:** 0 unconnected items (routing is complete). 11 real errors, see F9 and F10 in [hardware-spec.md §8](../../hardware-spec.md#8-findings-to-check-before-the-next-board). The rest are silkscreen warnings.
- **ERC:** about 240 items, nearly all from the conversion (imported symbols have no pin types, net names differ in letter case). Worth a clean-up pass before the next revision, not a sign of a broken design.
- **Schematic vs PCB:** the nets match apart from naming. The `QI` header pins are swapped between schematic and PCB, which doesn't matter for an AC coil.

## As built (owner, Dec 2026)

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

## Bill of materials (active parts and connectors)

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

## Power path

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

The AUIRF7343Q is the main power switch (answers README open question 4).

Single Li-ion cell (one `BAT` header). The 2 × 18650 pack in the README belongs to the older module-based float.

## ESP32-C3 GPIO allocation (from netlist)

| GPIO | Net | Goes to | Function |
|---|---|---|---|
| 0 | `GPIOD0` | D2 → power latch | **Power hold** (high = stay on) |
| 1 | — | not connected | free |
| 2 | `GPIO8/GPIO2` | R12 10 kΩ → 3.3 V | strapping pull-up (tied to GPIO8, see hardware-spec.md §8) |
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

## Connectors

| Connector | Pin 1 | Pin 2 | Pin 3 | Pin 4 |
|---|---|---|---|---|
| CN2 (HY2.0-4P, sensor) | GPIO4 ECHO | GPIO3 TRIG | GND | +pwr (battery voltage, 3.0–4.2 V) |
| H1 (2.54 mm, USB) | USB 5 V (`+PWR` on the PCB) | GPIO18 D− | GPIO19 D+ | GND |
