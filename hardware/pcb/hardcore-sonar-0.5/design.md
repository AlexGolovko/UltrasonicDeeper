# hardcore-sonar 0.5: design

The [0.4](../hardcore-sonar-0.4/design.md) power and charging circuit with GPS, a TUSS4470 sonar chip instead of the JSN-SR04T, and parts JLCPCB can place from stock. KiCad 9 project and `schematic.pdf` in [`kicad/`](kicad/); order files in [`jlcpcb/`](jlcpcb/) (`gerber-jlcpcb.zip`, `bom-jlcpcb.csv`, `cpl-jlcpcb.csv`); `pcb-render.png` for a quick look.

> **Do not order yet.** The whole [sonar circuit](#sonar), the four [sockets](#sockets), the single status LED, GPS (with its L2 coil), the new C2 value, the new L1 coil, the cheaper U3 with its three small parts, the battery divider on GPIO1 with C29, and the two capacitors at the charger's battery output (C30, C31) are only in the schematic. The PCB, `jlcpcb/` and `pcb-render.png` still show the board without them, and are out of date until the layout is done and the files are exported again.

Goal and status: [proposal.md](proposal.md), [tasks.md](tasks.md).

![hardcore-sonar 0.5, top](pcb-render.png)

Datasheets of the parts new in 0.5: [`datasheets/`](datasheets/README.md). All other parts: [0.4 datasheets](../hardcore-sonar-0.4/datasheets/README.md).


## Changes from 0.4


| Change | Detail |
|---|---|
| Passives 1206 → 0603 | All resistors and capacitors, each with its own correct LCSC number (0.4's numbers were placeholders) |
| R26 422 Ω 1206 → 430 Ω 0603 | C23170 (Preferred). R26 + R28 set the battery charge current: 622 → 630 Ω, so about 0.5 A (314 / 630), −1 %. Too fast for many cells below about 500 mAh; a larger R26 lowers it. Placed centred over the U8_13 track that runs under it |
| R29 2.43 kΩ → 2.4 kΩ | C22940 (Basic), +1 % on the value it sets |
| C24 1.8 nF + C14 100 pF → C24 1.5 nF + C14 330 pF C0G | C1595 (Preferred) + C1664 (Basic). Same total, 1.83 nF vs 1.9 nF (−4 %, inside the parts' ±10 %) |
| U7 IRF7343 (dual FET, SOIC-8) → Q8 AO3400A + Q9 AO3401A | C20917 + C15127 (both Basic). Q8 N-FET: G = old U7 pin 2, S = GND, D = Q9 gate. Q9 P-FET: S = VTOUCH, D = +PWR. Same soft power latch; also fixes F11 ([hardware-spec.md §8](../../hardware-spec.md#8-findings-to-check-before-the-next-board)) |
| Q5, Q7 2N3906S-RTK/PS → MMBT3906 | C7420354 (Preferred). The copper already matches the standard SOT-23 pinout (B-E-C), so no re-routing; the footprint was renumbered |
| D3 RGB LED (THT) → one red LED | D3 red 0603 C2286, now on GPIO10 with R20. The sonar chip needs GPIO6 and GPIO7, so green and blue are gone. Removes the F10 annular-ring problem |
| JSN-SR04T and CN2 → TUSS4470 | See [Sonar](#sonar) |
| GPIO2 and GPIO8 split | On 0.4 they are joined. Now each has its own 10 kΩ pull-up (R40, R12) |
| DS18B20 on GPIO4 | With its own pull-up R41 (4.7 kΩ, C23162). It no longer shares a pin with the power latch |
| CD4148WP → 1N4148W | SOD-123, C81598 (Basic) |
| IRLML2244-VB → AO3401A | Q6, same SOT-23 pinout, C15127 (Basic) |
| Red LEDs CH1, CH2 → 0603 | KT-0603R, C2286 (Basic) |
| BAT and QI headers → JST PH sockets | See [Sockets](#sockets) |
| Headers BOOT, RESET, H1 | Not fitted (DNP): solder pads, H1 for USB wires |
| L1 CMP321609UD2R2MT → FNR4020S2R2MT | C167825, 4 × 4 × 2 mm instead of 3.2 × 1.6 mm, so its pads change. The old datasheet gives no saturation current; this coil saturates at 3.4 A worst case, above U3's limit of 1.6–2.0 A |
| U3 TPS63001 → TPS63000 + R33, R34, C28 | C24966, $0.83 instead of $1.62. Same chip and package, but the voltage is set outside. See [3.3 V supply](#33-v-supply) |
| U1 SAM-M10Q → ATGM336H-6N-74 | C5804601. The old module was drawn but never wired. See [GPS](#gps) |
| C2 100 pF → 100 nF | C14663 (Basic), on U3's VINA pin, the value TI lists. Less noise on the 3.3 V rail that now also feeds GPS |
| Battery divider R11/R19: GPIO5 → GPIO1, + C29 100 nF | C29 is C14663 (Basic). See [Battery measurement](#battery-measurement) |
| C30 1 µF + C31 100 nF, new | At U8's BAT pin (VBAT to GND), as the BQ51050B datasheet lists; 0.4 has no capacitor there. C15849 and C14663, both already on the board, so no new fee. **For the layout:** right next to U8 pin 4 |
| C25 stays 4.7 µF | C19666, rated 16 V *(from distributor listings)*. U8 limits this voltage at 15.5 V at most, so it fits, with little margin |
| Routing | Tracks re-attached to the smaller pads with short stubs; GPIO18 and +PWR moved away from the board edge (F9) |

## Sonar

U9 (TUSS4470) sends a 200 kHz burst into the transducer and gives back the strength of the echo as a voltage, which the ESP32 samples. The circuit is drawn from TI's datasheet and was compared with Open Echo. It is **not bench-tested**.

| Ref | Part | LCSC | Job |
|---|---|---|---|
| U9 | TUSS4470TRTJR | C1855776 | Sonar chip: drives the transducer, amplifies the echo |
| U10, L3, D8 | LM2733XMFX, 10 µH 1.3 A, B5819W | C80169, C16218, C8598 | Boost converter: makes 22 V from `+PWR` |
| R35, R36, C47 | 220 kΩ, 13 kΩ, 100 pF | C22961, C22797, C14858 | Set it: 1.23 V × (1 + 220 / 13) = 22.05 V. C47 keeps it stable |
| C39; C40, C46 | 10 µF 25 V; 2 × 10 µF 50 V | C15850; C13585 | Boost input and output |
| R42, C37, C38 | 10 Ω, 1 µF, 100 nF (both 50 V) | C17903, C28323, C14663 | Smooth U9's 22 V supply (VPWR) |
| C36, C45 | 2 × 10 µF 50 V | C13585 | Store the energy for each burst (VDRV) |
| FB2, C41, C42, C43 | Ferrite bead, 1 µF, 100 nF, 10 nF | C1002, C15849, C14663, C57112 | U9's 3.3 V supply (VDD) |
| R39 + R43, C44 | 2 × 100 Ω, 330 pF 50 V C0G | C17901, C1664 | Bring the echo from S+ to the input INP |
| C32, C34 | 3.3 nF, 22 nF | C1613, C21122 | Filters for 200 kHz. C33 and C35 beside them are empty, for another frequency later |
| R37, R38 | 10 kΩ, 33 kΩ | C25804, C4216 | Lower the echo voltage for the ESP32: 3.3 V becomes 2.53 V |
| R44 | 0 Ω | C21189 | The only link between the sonar ground SGND and GND |
| TP1–TP7 | Test pads | none | VPWR, VDD, VDRV, VOUT, IO2, OUT3, OUT4 |

| GPIO | Job |
|---|---|
| 2 | IO2: the burst |
| 3 | VOUT: the echo, through R37 / R38 |
| 5, 6, 7, 8 | SPI: SDO (chip to ESP32), SCLK, SDI (ESP32 to chip), NCS |
| 4 | DS18B20 |
| 10 | Status LED D3 |

- **Transmit strength is set in software** (register 0x16). Use at most setting 0xE (19 V) until the bench test shows that 0xF (20 V) works: at worst tolerances 22 V is slightly too low for it.
- **The boost is near its limit at 3.0 V:** it needs 87 % duty cycle without losses and about 89-90 % with them *(estimate)*. TI guarantees 87 % (93 % typical), so 22 V may sag when the battery is almost empty. Measure it at TP1.
- **The boost cannot be switched off while listening.** It runs whenever the float is on, so its noise must be measured.
- **D8:** its 40 V rating is from the JLCPCB listing; the datasheet has not been read.
- **Strongest echoes are cut flat** above about 3.26 V at VOUT. The pin is safe (2.65 V at most), and depth is hardly affected.

**For the layout:**

- C32, C34, SGND and the cable shield get their own ground area, joined to GND only at R44. The current of every ping flows through R44: place it right next to U9 (pin 14 and the pad) and the ground pads of C36 and C45, with wide copper and vias.
- INP, INN and VOUT short, away from SPI, IO2, both converters and the antennas.
- C37 and C38 right at U9's VPWR pin. The boost loop (U10, D8, C40, C46) as small as possible.
- L3 uses KiCad's footprint for a similar coil (CKCS6028): 6.6 mm across the pads with a 1.8 mm gap, where the drawing gives 6.3 and 2.0 mm. Check or redraw it.
- Room: about 13 × 14 mm for the chip and 11 × 10 mm for the boost *(estimate)*.

## Sockets

JST PH, 2.0 mm, lying flat, 4.8 mm high. JLCPCB does not fit them, so they add no fee; they are through-hole and soldered at home.

| Ref | Part | Silkscreen title | Pins |
|---|---|---|---|
| BAT | S2B-PH-K-S | `BATTERY` | `+`, `−` |
| QI | S2B-PH-K-S | `QI` | none, no polarity |
| TEMP | S3B-PH-K-S | `TEMP` | `3V3 DQ GND` |
| SONAR | S4B-PH-K-S | `SONAR` | `S+ SH SH S-` (SH = cable shield) |

**Warnings:**

- **Up to 40 V peak to peak at `S+` and `S-` while pinging.** Both are driven and neither is ground: never connect one to ground, and do not touch them.
- **The battery and coil plugs fit each other's socket.** Swapped, the battery ends up on the charger's coil input; treat that as dangerous. In the layout, put BAT and QI on different edges, QI next to U8, and cut each lead so it reaches only its own socket. A 2-pin plug may also go into TEMP or SONAR.
- **Battery polarity:** sellers wire PH plugs both ways. Check with a multimeter before the first connection of every battery.
- **Battery:** buy a protected pack with leads already on it. Never solder to the cell. Plug it in last, after the tests on a bench supply.
- "PH2.0" clone plugs may not fit JST sockets. Buy sockets and leads as a set.

## 3.3 V supply

U3 (TPS63000) makes 3.3 V from the battery or USB. TPS63001 has the voltage-setting resistors inside; TPS63000 needs them on the board, and costs half as much.

| Ref | Part | LCSC | Job |
|---|---|---|---|
| R33, R34 | 220 kΩ, 39 kΩ, 1 % | C22961, C23153 | Set the voltage: 0.5 V × (1 + 220 / 39) = 3.32 V |
| C28 | 10 pF | C1634 | Helps U3 react to sudden load changes, such as Wi-Fi bursts. Value from TI's formula, 2.2 µs / R33 |

- **Accuracy:** about 3.20–3.45 V at worst *(calculated from the part tolerances, not measured)*. The ESP32 needs 3.0–3.6 V, GPS 2.7–3.6 V.
- **Fees:** all three parts are free, and 220 kΩ and 10 pF are already used elsewhere on the board.
- **For the layout:** keep R33, R34 and C28 right next to U3's pins 9 and 10, away from L1. Noise there ends up on the 3.3 V rail.

## Battery measurement

The ESP32-C3 measures the battery itself, on GPIO1. R11 and R19 (220 kΩ each) halve the voltage, and C29 (100 nF) steadies it.

- **Why not GPIO5, as on 0.4:** GPIO5 is on the chip's second ADC, which Espressif no longer supports because its results are unreliable. GPIO1 is on the first ADC, which Espressif calibrates at the factory.
- **Accuracy:** about ±0.11 V at worst *(calculated from the datasheet and resistor tolerances, not measured)*, with no calibration per board. That is enough for 4–5 battery bars, not for a percentage.
- **Voltage at the pin:** 2.1 V with a full battery, 2.5 V on USB. Both are safe.
- **Why no fuel gauge chip:** the MAX17048 is an Extended part (about $3 per order, plus $1.95 each), and bars are enough (owner, Dec 2026).
- **Fees:** none added. 100 nF is already used elsewhere on the board.
- **For the layout:** keep C29 right next to U2's GPIO1 pin.

## GPS

| Ref | Part | LCSC | Job |
|---|---|---|---|
| U1 | ATGM336H-6N-74 | C5804601 | GPS, BeiDou, Galileo and GLONASS receiver |
| FB1 | GZ1608D601TF, 600 Ω at 100 MHz | C1002 | Ferrite bead: keeps switching noise from the +3.3 V rail out of the GPS supply |
| C26, C27 | 10 µF, 100 nF | C19702, C14663 | Smooth the GPS supply |
| R32 | 10 kΩ | C25804 | Holds ON/OFF high, so GPS runs whenever the float is on |
| L2 | SDCL1608C68NJTDF, 68 nH | C13415 | Feeds 3.3 V to the active antenna through its cable. The GPS manual draws 47 nH; 68 nH is the closest free value and should work as well, by calculation ([why](#why-l2-is-68-nh)) |
| J1 | U.FL-R-SMT-1(80) | C88374 | Antenna socket |

- **Serial:** GPIO20 (RX) reads from U1 pin 2 and GPIO21 (TX) writes to U1 pin 3, at 115200 baud. The `RX` and `TX` test pads stay on the same nets.
- **Antenna:** active, 3.3 V, plug type U.FL / IPEX-1 / MHF I, bought separately.
- **For the layout:** print `GPS` next to J1 and `WIFI` next to the ESP32's own socket. Both take the same plug.

### Why L2 is 68 nH

L2 must pass the antenna's supply current but block the GPS signal, so the signal goes to the receiver and not into the supply.

- **Current:** rated 300 mA; the module limits the antenna to 50 mA.
- **Blocking:** at 1575 MHz it is at least about 330 Ω against the 50 Ω antenna line, a loss of about 0.03 dB *(calculated from the 900 MHz minimum self-resonance in the datasheet, not measured)*. The antenna adds 15–30 dB, so this does not matter.
- **Size:** 0603, same pads as the 47 nH coil (LQW18AN47NJ00D, C98077), which can go back in if reception is poor.

## Parts that still pay the Extended fee

Parts that still carry the JLCPCB Extended fee (10, about $30 per order), because no free part can do the job (JLCPCB catalogue checked again 24 Dec 2026):

| Part | Why no free alternative |
|---|---|
| U2 ESP32-C3-WROOM-02U-N4 (C2926676) | No ESP32 of any size is Basic or Preferred. The smaller ESP32-C3-MINI-1U-N4 (C2911374, 13.2 × 12.5 mm, U.FL, all GPIOs) also pays the fee |
| U3 TPS63000 (C24966) + L1 2.2 µH (C167825) | Free inductors are signal types (≤ 50 mA); free regulators cannot give 3.3 V at ~350 mA Wi-Fi peaks from a 3.0–4.2 V cell |
| U5 TTP233H (C2890349) | Only free alternative is a push button, which does not suit a sealed float |
| U8 BQ51050B (C133307) | No Qi receiver is free |
| U1 ATGM336H-6N-74 (C5804601), J1 (C88374) | GPS module and its antenna socket. No GPS module or RF socket is free |
| U9 TUSS4470 (C1855776) | The sonar chip itself. Only 642 in stock on 24 Dec 2026: check again right before ordering |
| U10 LM2733X (C80169) + L3 10 µH (C16218) | The 22 V supply. No free 10 µH coil was found that carries enough current |

## Checks

The PCB checks below are for the board **without GPS and without the sonar circuit** and must be repeated after the layout.

DRC 0 errors and 0 unconnected with JLCPCB-style rules (0.127 mm clearance and track, 0.2 mm to edge). Apart from the sonar circuit, the sockets, the LEDs, GPS, C2, L1, U3 with R33, R34 and C28, the battery divider on GPIO1 with C29, and C30 and C31, schematic and PCB match (only net names differ). Check part rotations and the LED polarity in JLCPCB's placement preview before paying.

## Firmware

**Do not flash the current firmware on this board.** It is written for the JSN-SR04T and drives pins that now belong to the sonar chip. 0.5 needs new firmware for the TUSS4470, which is a separate change and does not exist yet.

The battery is on GPIO1. In today's MicroPython code that is `BATTERY = 1` in `pins.py` (the default, 5, is for the XIAO floats); the new firmware is planned in Rust and must do the same. On GPIO1, `battery.py` uses the factory-calibrated `ADC.read_uv()` × 2, without the 0.9237 factor. Not tested on a board yet.

GPS is not used yet: that needs its own change. The only LED the firmware controls is the red D3 on GPIO10.
