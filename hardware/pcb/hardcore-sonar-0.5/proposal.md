# hardcore-sonar 0.5: proposal

## Why

0.4 works, but it was hand-soldered from 1206 parts, and its BOM had placeholder LCSC numbers. The owner will not hand-assemble again (Dec 2026), and JLCPCB charges a fee for every Extended part type in an order. The next prototype must come assembled from JLCPCB stock at low cost.

## What

Keep the 0.4 power and charging circuit, change parts, add GPS, and replace the JSN-SR04T with a TUSS4470 sonar chip:

- All passives 1206 → 0603, each with a correct LCSC number.
- Every part that has a free JLCPCB part (Basic or Preferred Extended) uses it: U7 becomes two SOT-23 MOSFETs, the through-hole RGB LED becomes one red status LED, Q5/Q7 become MMBT3906, and R26, R29 and C24 take the nearest free values.
- Five parts from 0.4 keep the fee because nothing free can do their job: ESP32-C3 module, the 3.3 V regulator with its inductor (now the cheaper TPS63000), TTP233H and BQ51050B (owner decision, Dec 2026).
- GPS on board: an ATGM336H-6N-74 module with a U.FL socket for a small active antenna (owner, Dec 2026). It adds two fee parts. **It is in the schematic only; the PCB layout and order files do not have it yet.**
- Battery voltage is measured on GPIO1 instead of GPIO5, with one extra free capacitor, so the reading needs no calibration per board. **Also in the schematic only.**
- **TUSS4470 instead of the JSN-SR04T**, with its own 22 V supply and no way back to the JSN (owner, 24 Dec 2026). It gives the whole echo instead of one distance. It adds three fee parts. **Also in the schematic only.** Why and how: [hardware-spec.md §7](../../hardware-spec.md#7-goal-hardware-next-generation-05--tuss4470).
- Battery, Qi coil, temperature probe and transducer plug into JST PH sockets, which are soldered at home.

## Impact

- 10 fee parts instead of 0.4's 13, about $30 per order (not per board): five from 0.4, two for GPS, three for the sonar.
- Only the four through-hole sockets are soldered at home. The GPS antenna plugs in.
- Fixes findings F9, F10 and F11 from 0.4.
- **Needs new firmware, which does not exist yet.** The current JSN firmware must not be flashed on this board: it drives pins that now belong to the sonar chip. GPS is not used yet either; sending the position to the phone is a separate change.
- GPS and its antenna add about 52 mA at 3.3 V *(estimate, not measured)*.

Details: [design.md](design.md). Status: [tasks.md](tasks.md).
