# hardcore-sonar 0.5: design

The [0.4](../hardcore-sonar-0.4/design.md) power and charging circuit with GPS, a TUSS4470 sonar chip instead of the JSN-SR04T, and parts JLCPCB can place from stock. KiCad project (the board needs KiCad 10) and `schematic.pdf` in [`kicad/`](kicad/); order files in [`jlcpcb/`](jlcpcb/) (`gerber-jlcpcb.zip`, `bom-jlcpcb.csv`, `cpl-jlcpcb.csv`); `pcb-render.png` for a quick look.

> **Do not order yet.** The whole [sonar circuit](#sonar), the four [sockets](#sockets), the single status LED, GPS (with its L2 coil), the new C2 value, the new L1 coil, the cheaper U3 with its three small parts, the battery divider on GPIO1 with C29, the two capacitors at the charger's battery output (C30, C31), and the [fixes from the design review](#fixes-from-the-design-review) are now placed and routed, but nobody has checked the board in the case or built one yet. `jlcpcb/` and `pcb-render.png` still show the old board, and are out of date until the files are exported again.

Goal and status: [proposal.md](proposal.md), [tasks.md](tasks.md).

![hardcore-sonar 0.5, top](pcb-render.png)

Datasheets of the parts new in 0.5: [`datasheets/`](datasheets/README.md). All other parts: [0.4 datasheets](../hardcore-sonar-0.4/datasheets/README.md).


## Changes from 0.4


| Change | Detail |
|---|---|
| Passives 1206 → 0603 | All resistors and capacitors, each with its own correct LCSC number (0.4's numbers were placeholders) |
| R26 422 Ω 1206 → 430 Ω 0603 | C23170 (Preferred). R26 + R28 set the battery charge current: 622 → 630 Ω, so about 0.5 A (314 / 630), −1 %. Too fast for many cells below about 500 mAh; a larger R26 lowers it. |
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
| C25 4.7 µF → 10 µF 25 V, 0805 | C15850. See [Fixes from the design review](#fixes-from-the-design-review) |
| Routing | Tracks re-attached to the smaller pads with short stubs; GPIO18 and +PWR moved away from the board edge (F9) |

### Fixes from the design review

Agreed with the owner in Dec 2026. All added or changed parts are Basic or already on the board, so no new fee. None of it is bench-tested.

| Change | Why |
|---|---|
| C48 10 µF (C19702) at Q8's gate, R17 100 kΩ → 220 kΩ (C22961) | Keeps the power on for about 1 s *(calculated)* while the ESP32 restarts. The price: switching off takes about 1–4 s *(calculated)* |
| Q10 AO3401A (C15127) between the BAT socket and VBAT | Protects the board if the battery is plugged in reversed. It does **not** help if that happens while charging |
| R31 → a 10 kΩ temperature sensor on wires (NTC) | Stops charging when the cell is too cold or too hot. See [Battery temperature sensor](#battery-temperature-sensor) |
| C25 4.7 µF → 10 µF 25 V (C15850) | More voltage margin: U8 limits this voltage at up to 15.5 V, and the old part was rated 16 V |
| C41 1 µF → 10 µF (C19702), C42 closer to U9 pin 10 | Steadier supply for the sonar chip |
| C8 100 pF → 100 nF (C14663) | The usual value for a supply capacitor |
| C49 100 pF (C14858) at the ESP32's GPIO3 pin | Small noise filter on the echo line. Shifts depth by less than 1 mm *(calculated)* |
| 8 vias in U8's pad, 4 in U3's | Carry heat to the ground on the bottom |
| At least 0.25 mm around the high-voltage lines | They carry 22 V and up to 40 V peaks |
| More distance around the echo lines, filled with ground copper | Ground shields better than an empty gap |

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
| FB2, C41, C42, C43 | Ferrite bead, 10 µF, 100 nF, 10 nF | C1002, C19702, C14663, C57112 | U9's 3.3 V supply (VDD) |
| R39 + R43, C44 | 2 × 100 Ω, 330 pF 50 V C0G | C17901, C1664 | Bring the echo from S+ to the input INP |
| C32, C34 | 3.3 nF, 22 nF | C1613, C21122 | Filters for 200 kHz. C33 and C35 beside them are empty, for another frequency later |
| R37, R38 | 10 kΩ, 33 kΩ | C25804, C4216 | Lower the echo voltage for the ESP32: 3.3 V becomes 2.53 V |
| C49 | 100 pF | C14858 | Small noise filter on the echo line, at the ESP32 pin |
| R44 | 0 Ω | C21189 | The only link between the sonar ground SGND and GND |
| TP1–TP7 | Test pads | none | VPWR, VDD, VDRV, VOUT, IO2, OUT3, OUT4 |
| TP8–TP13 | Test holes (TP11: pad) | none | VBAT, VTOUCH, 3V3, RECT, GND, GND. Printed with these names, not TP numbers |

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
- **D8** is rated 40 V ([datasheet](datasheets/README.md)), and the boost makes 22 V.
- **Strongest echoes are cut flat** above about 3.26 V at VOUT. The pin is safe (2.65 V at most), and depth is hardly affected.

**For the layout:**

- C32, C34, SGND and the cable shield get their own ground area, joined to GND only at R44. The current of every ping flows through R44: place it right next to U9 (pin 14 and the pad) and the ground pads of C36 and C45, with wide copper and vias.
- INP, INN and VOUT short, away from SPI, IO2, both converters and the antennas.
- C37 and C38 right at U9's VPWR pin. The boost loop (U10, D8, C40, C46) as small as possible.
- L3 has its own footprint, drawn from the datasheet: see [Footprints and old pads](#footprints-and-old-pads).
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

**Where they are** (all underneath, opening outwards; seen from above, touch pad at the bottom): SONAR at the top, TEMP upper right, QI lower right next to U8, BAT lower left. [`template-1to1.pdf`](template-1to1.pdf) shows them at real size for the fit test.
- **Battery polarity:** sellers wire PH plugs both ways. Check with a multimeter before the first connection of every battery. Q10 protects the board from a reversed battery, but not while it is charging.
- **Battery:** buy a protected pack with leads already on it. Never solder to the cell. Plug it in last, after the tests on a bench supply.
- "PH2.0" clone plugs may not fit JST sockets. Buy sockets and leads as a set.

### Battery temperature sensor

Two wire holes marked `NTC`, underneath, near the bottom edge. Solder a 10 kΩ NTC thermistor (beta 3380) on wires there, either way round, and tape it to the battery. It is bought separately and is not in the JLCPCB order.

- **Too cold or too hot:** charging stops below about 0 °C and above about 60 °C. From 45 to 60 °C it is slower and stops at a lower voltage *(calculated from the BQ51050B datasheet)*.
- **Without the sensor the battery does not charge** *(assumption from the datasheet)*. For a bench test, a plain 10 kΩ resistor in the holes acts as 25 °C, but then nothing guards the battery.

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

Routed board, Dec 2026, checked in KiCad only (nothing measured on a real board):

- **Design rules:** 0 errors and 0 unconnected, with 0.127 mm spacing, 0.15 mm tracks and 0.2 mm from copper to the edge. 0.2 mm is [JLCPCB's minimum](https://jlcpcb.com/capabilities/pcb-capabilities) for a milled edge, and the board touches it at two spots: the `+PWR` area on the left and the touch pad at the bottom. **Order a milled (routed) outline, not V-cut:** V-cut needs 0.4 mm.
- **Electrical rules (schematic):** 0 errors.
- **High-voltage lines** (S+, S−, 22 V, VPWR, VDRV, OUT3, OUT4 and the parts between): at least 0.25 mm to everything else. The exception is inside U9's own footprint, where the pins are only 0.5 mm apart: 0.15 mm there (`hardcore-sonar-0.5.kicad_dru`).
- **Echo line to GPIO3:** about 32 mm long and at least 0.43 mm from other signals, except next to its parts (0.16 mm at R37). VOUT and GPIO2 run 0.13 mm apart for a short stretch beside U9.
- **Weakest point:** only about 47% of the GPIO3 line has ground directly on the other side of the board, because other signals cross there. 83% has ground beside it. Measure the noise at the bench.
- **Schematic and PCB:** 0 differences, part numbers included.
- **Two layers are enough.** Unbroken ground on the bottom: 100% under U1 and U10, 98% under U8, 97% under U3, 72% under U9. The gaps under U9 are mostly the sonar signals.
- **SGND touches GND only at R44.**
- **Routing by hand:** antenna line, sonar inputs, both converters, battery, charger power path. A small script routed the slow signals and the charger's low-current ones.
- **U9's nine thermal vias** have 0.3 mm holes instead of 0.2 mm, to meet the 0.3 mm minimum in the project's rules.
- **Q6 and U5:** the "no copper pour" areas in their EasyEDA footprints are switched off, because they blocked the ground and power areas.
- **Part labels:** 36 of the small ones are hidden, because there is no room to print them. Look those parts up in KiCad.

Check part rotations and the LED polarity in JLCPCB's placement preview before paying.

### Footprints and old pads

Compared with the datasheet drawings (Dec 2026), not yet with real parts:

| Part | KiCad footprint | Result |
|---|---|---|
| L3 SMRH5D28 | `hardcore-sonar:L_SMRH5D28` | Redrawn: pads 2.15 × 6.3 mm, 2.0 mm gap. The CKCS6028 footprint used before did not match |
| L1 FNR4020S | `Inductor_SMD:L_Changjiang_FNR4020S` | Correct: pads 1.1 × 3.7 mm, 1.9 mm gap. The name used before does not exist in KiCad |
| U1 ATGM336H-6N | `RF_GPS:Quectel_L76` | Correct: pads and pin order match. The library reserves 17.6 × 16.2 mm for a 9.7 × 10.1 mm module; on this board it is cut down to the pads and body plus 0.25 mm |
| J1 U.FL-R-SMT-1 | Hirose U.FL | Correct |
| BAT, QI, TEMP, SONAR | `JST_PH_SxB-PH-K` | Correct: 0.75 mm holes, 2.0 mm apart, pin 1 on the right side. SONAR pad 4 is made narrower (1.1 × 1.5 mm) to keep its distance |

The project's own footprints are in `kicad/hardcore-sonar.pretty`.

Seven loose test pads from the old board (`Pad_gge…`) are not in the schematic. Positions are in mm from the board centre, x to the right, y down. TX and RX are where they are now, the removed pads where they were:

| Pad | Net | Position | Decision |
|---|---|---|---|
| 19443 | TX | 6.7, −3.5 | Keep: the only easy way to reach the GPS serial line |
| 19440 | RX | 4.4, −4.0 | Keep, same reason |
| 19485 | +PWR | −28.6, −9.8 | Remove: also on H1, and too close to the edge |
| 19482 | +3.3V | −14.2, −4.1 | Remove: also on TEMP, `3V3` |
| 19479 | VBAT | 14.2, 12.3 | Remove. Not on BAT, `+`: Q10 sits between them. TP8 replaces it |
| 19431 | VTOUCH | 9.5, 25.9 | Remove: also on U5 pin 5 |
| 19425 | U5 pin 6 | 8.5, 24.6 | Remove: the pin is not used |

TP1–TP7 stay. They are in the schematic and come onto the board with the new parts: VPWR, VDD, VDRV, VOUT, IO2, OUT3, OUT4.

### Test points and test flow

**TP8–TP13 are in the KiCad files** (Dec 2026). They are bare copper: not in the parts list, no assembly fee. TP8 sits 0.35 mm from a pad of Q6, so check after assembly that no solder ran into the hole. Expected values come from the schematic and datasheets; nothing has been measured yet.

```
 BAT --> Q10 --> VBAT --> Q6 --> VTOUCH --> Q9 --> +PWR --+--> U3 ---> 3V3 --> ESP32, GPS
        reverse   ^            always on   on/off         |               \-> VDD (TP2)
        guard     |                        switch         +--> U10 --> 22V --> VPWR (TP1)
 QI --> U8 --> RECT-+
```

Black probe on GND. Run the float from the battery, USB unplugged. Measure in this order; **the first wrong value shows the broken block**:

| Step | Question | Where | Good value | If wrong, look at |
|---|---|---|---|---|
| 1 | Does battery power get past the reverse guard? | `VBAT` (TP8, hole) | Same as the battery, 3.0–4.2 V | BAT socket, Q10 |
| 2 | Does the touch chip have power? | `VTOUCH` (TP9, hole) | Close to VBAT, even when off | Q6 |
| 3 | Does the float switch on? | `+PWR`, H1 pin 1 | 0 V when off, close to VTOUCH when on | U5, Q9 |
| 4 | Do the ESP32 and GPS have power? | `3V3` (TP10, hole) | 3.20–3.45 V | U3, L1 |
| 5 | Does the sonar chip have power? | TP2 (VDD) | At least 3.1 V | FB2 |
| 6 | Does the sonar have its high voltage? | TP1 (VPWR) | About 22 V | U10, L3, R42 |
| 7 | Is there an echo? | TP4 (VOUT), oscilloscope | A pulse after each ping; needs the TUSS4470 firmware | U9, SONAR socket |

Charging, with the float on a Qi pad:

| Step | Question | Where | Good value | If wrong, look at |
|---|---|---|---|---|
| 1 | Does the coil deliver power? | `RECT` (TP11, pad; also on C25) | About 5.1 V, or about 0.3 V above VBAT during fast charging | Coil, QI socket, position on the pad |
| 2 | Is it charging? | LED CH2 | Lit | If RECT is good: NTC sensor, or the battery is full |
| 3 | How much current? | Multimeter in series with the battery lead | About 0.5 A in fast charging | The resistors at U8's ILIM pin, starting with R26 |

- **GND points:** TP12 near the charger, TP13 near the sonar, also on H1 pin 4, BOOT and RESET.
- **Careful:** TP1, TP3, TP6 and TP7 carry the sonar's high voltage, up to 40 V. Do not let the probe slip.
- **Other LEDs:** CH1 lights on touch, D3 is controlled by the firmware.

## Firmware

**Do not flash the MicroPython firmware on this board.** It is written for the JSN-SR04T and drives pins that now belong to the sonar chip. 0.5 needs the Rust firmware in `firmware/rust/`, not tested on a board yet.

Everything the firmware must do for this board is in [`firmware/tasks.md`](../../../firmware/tasks.md).
