# hardcore-sonar 0.5: design

The [0.4](../hardcore-sonar-0.4/design.md) circuit with GPS added and with parts JLCPCB can place from stock. KiCad 9 project and `schematic.pdf` in [`kicad/`](kicad/); order files in [`jlcpcb/`](jlcpcb/) (`gerber-jlcpcb.zip`, `bom-jlcpcb.csv`, `cpl-jlcpcb.csv`); `pcb-render.png` for a quick look.

> **Do not order yet.** GPS (with its L2 coil), the new C2 value, the new L1 coil, the cheaper U3 with its three small parts, the battery divider on GPIO1 with C29, and the two capacitors at the charger's battery output (C30, C31) are only in the schematic. The PCB, `jlcpcb/` and `pcb-render.png` still show the board without them, and are out of date until the layout is done and the files are exported again.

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
| D3 RGB LED (THT) → three single LEDs | D3 red 0603 C2286 (GPIO7), D6 green 0805 C2297 (GPIO6), D7 white 0603 C2290 (GPIO10, replaces blue: no free blue LED). Same pins and resistors. Removes the F10 annular-ring problem |
| CN2 HY2.0 connector | Not fitted: its pads stay, solder the JSN-SR04T wires straight on |
| CD4148WP → 1N4148W | SOD-123, C81598 (Basic) |
| IRLML2244-VB → AO3401A | Q6, same SOT-23 pinout, C15127 (Basic) |
| Red LEDs CH1, CH2 → 0603 | KT-0603R, C2286 (Basic) |
| Headers BAT, QI, BOOT, RESET, H1 | Not fitted (DNP): solder pads for battery, coil and USB wires |
| L1 CMP321609UD2R2MT → FNR4020S2R2MT | C167825, 4 × 4 × 2 mm instead of 3.2 × 1.6 mm, so its pads change. The old datasheet gives no saturation current; this coil saturates at 3.4 A worst case, above U3's limit of 1.6–2.0 A |
| U3 TPS63001 → TPS63000 + R33, R34, C28 | C24966, $0.83 instead of $1.62. Same chip and package, but the voltage is set outside. See [3.3 V supply](#33-v-supply) |
| U1 SAM-M10Q → ATGM336H-6N-74 | C5804601. The old module was drawn but never wired. See [GPS](#gps) |
| C2 100 pF → 100 nF | C14663 (Basic), on U3's VINA pin, the value TI lists. Less noise on the 3.3 V rail that now also feeds GPS |
| Battery divider R11/R19: GPIO5 → GPIO1, + C29 100 nF | C29 is C14663 (Basic). See [Battery measurement](#battery-measurement) |
| C30 1 µF + C31 100 nF, new | At U8's BAT pin (VBAT to GND), as the BQ51050B datasheet lists; 0.4 has no capacitor there. C15849 and C14663, both already on the board, so no new fee. **For the layout:** right next to U8 pin 4 |
| C25 stays 4.7 µF | C19666, rated 16 V *(from distributor listings)*. U8 limits this voltage at 15.5 V at most, so it fits, with little margin |
| Routing | Tracks re-attached to the smaller pads with short stubs; GPIO18 and +PWR moved away from the board edge (F9) |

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

Parts that still carry the JLCPCB Extended fee (7, about $21 per order), because no free part can do the job (JLCPCB catalogue checked again 24 Dec 2026):

| Part | Why no free alternative |
|---|---|
| U2 ESP32-C3-WROOM-02U-N4 (C2926676) | No ESP32 of any size is Basic or Preferred. The smaller ESP32-C3-MINI-1U-N4 (C2911374, 13.2 × 12.5 mm, U.FL, all GPIOs) also pays the fee |
| U3 TPS63000 (C24966) + L1 2.2 µH (C167825) | Free inductors are signal types (≤ 50 mA); free regulators cannot give 3.3 V at ~350 mA Wi-Fi peaks from a 3.0–4.2 V cell |
| U5 TTP233H (C2890349) | Only free alternative is a push button, which does not suit a sealed float |
| U8 BQ51050B (C133307) | No Qi receiver is free |
| U1 ATGM336H-6N-74 (C5804601), J1 (C88374) | GPS module and its antenna socket. No GPS module or RF socket is free |

## Checks

The PCB checks below are for the board **without GPS** and must be repeated after the layout.

DRC 0 errors and 0 unconnected with JLCPCB-style rules (0.127 mm clearance and track, 0.2 mm to edge). Apart from GPS, C2, L1, U3 with R33, R34 and C28, the battery divider on GPIO1 with C29, and C30 and C31, schematic and PCB match (only net names differ). Check part rotations and the LED polarity in JLCPCB's placement preview before paying.

## Firmware

No change needed for depth.

**Before flashing a 0.5 board, set `BATTERY = 1` in `pins.py`.** The default, 5, is for the XIAO floats. On GPIO1, `battery.py` uses the factory-calibrated `ADC.read_uv()` × 2, without the 0.9237 factor. Not tested on a board yet.

GPS is not used yet: that needs its own change. The LEDs keep their pins (red GPIO7, green GPIO6, white GPIO10). `pins.py` still calls GPIO10 `BLUE`, which now lights the white LED.
