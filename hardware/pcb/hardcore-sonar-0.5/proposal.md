# hardcore-sonar 0.5: proposal

## Why

0.4 works, but it was hand-soldered from 1206 parts, and its BOM had placeholder LCSC numbers. The owner will not hand-assemble again (Dec 2026), and JLCPCB charges a fee for every Extended part type in an order. The next prototype must come assembled from JLCPCB stock at low cost.

## What

Keep the 0.4 schematic and layout, and change only parts:

- All passives 1206 → 0603, each with a correct LCSC number.
- Every part that has a free JLCPCB part (Basic or Preferred Extended) uses it: U7 becomes two SOT-23 MOSFETs, the through-hole RGB LED becomes three single LEDs, CN2 becomes bare pads, Q5/Q7 become MMBT3906, and R26, R29 and C24 take the nearest free values.
- Five parts keep the fee because nothing free can do their job: ESP32-C3 module, TPS63001 with its inductor, TTP233H and BQ51050B (owner decision, Dec 2026).
- No GPS, no new sensor. Those belong to the next-generation work ([hardware-spec.md §7](../../hardware-spec.md#7-goal-hardware-next-generation-05--tuss4470)).

## Impact

- Fee parts drop from 13 to 5, about $15 per order (not per board).
- Only wires are soldered at home: battery, Qi coil, JSN-SR04T.
- Fixes findings F9, F10 and F11 from 0.4.
- Firmware runs unchanged.

Details: [design.md](design.md). Status: [tasks.md](tasks.md).
