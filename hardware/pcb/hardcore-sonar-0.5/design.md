# hardcore-sonar 0.5: design

The [0.4](../hardcore-sonar-0.4/design.md) circuit, unchanged in function, with parts JLCPCB can place from stock. KiCad 9 project and `schematic.pdf` in [`kicad/`](kicad/); order files in [`jlcpcb/`](jlcpcb/) (`gerber-jlcpcb.zip`, `bom-jlcpcb.csv`, `cpl-jlcpcb.csv`); `pcb-render.png` for a quick look. Goal and status: [proposal.md](proposal.md), [tasks.md](tasks.md).

![hardcore-sonar 0.5, top](pcb-render.png)

Datasheets of the parts new in 0.5: [`datasheets/`](datasheets/README.md). All other parts: [0.4 datasheets](../hardcore-sonar-0.4/datasheets/README.md).


## Changes from 0.4


| Change | Detail |
|---|---|
| Passives 1206 → 0603 | All resistors and capacitors, each with its own correct LCSC number (0.4's numbers were placeholders) |
| R26 422 Ω 1206 → 430 Ω 0603 | C23170 (Preferred). Qi input current limit (R26 + R28) goes from 622 to 630 Ω, about −1 % *(my reading of the BQ51050B datasheet)*. Placed centred over the U8_13 track that runs under it |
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
| U1 SAM-M10Q | Not fitted (GPS is a separate piece of work) |
| Routing | Tracks re-attached to the smaller pads with short stubs; GPIO18 and +PWR moved away from the board edge (F9) |

## Parts that still pay the Extended fee

Parts that still carry the JLCPCB Extended fee (5, about $15 per order), because no free part can do the job:

| Part | Why no free alternative |
|---|---|
| U2 ESP32-C3-WROOM-02U-N4 (C2926676) | No ESP32 of any size is Basic or Preferred. The smaller ESP32-C3-MINI-1U-N4 (C2911374, 13.2 × 12.5 mm, U.FL, all GPIOs) also pays the fee |
| U3 TPS63001 (C28060) + L1 2.2 µH (C139249) | Free inductors are signal types (≤ 50 mA); free regulators cannot give 3.3 V at ~350 mA Wi-Fi peaks from a 3.0–4.2 V cell |
| U5 TTP233H (C2890349) | Only free alternative is a push button, which does not suit a sealed float |
| U8 BQ51050B (C133307) | No Qi receiver is free |

## Checks

DRC 0 errors and 0 unconnected with JLCPCB-style rules (0.127 mm clearance and track, 0.2 mm to edge). Schematic and PCB connections match (only net names differ; the schematic shows Q7's emitter as unconnected, a leftover of the EasyEDA import, while the PCB connects it to VBAT). Check part rotations and the LED polarity in JLCPCB's placement preview before paying.

## Firmware

No change needed. The LEDs keep their pins (red GPIO7, green GPIO6, white GPIO10). `pins.py` still calls GPIO10 `BLUE`, which now lights the white LED.
