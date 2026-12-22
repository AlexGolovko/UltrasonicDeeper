# hardcore-sonar 0.5: tasks

## Done (Dec 2026)

- [x] KiCad copy of 0.4 as the starting point
- [x] Passives 1206 → 0603 with correct LCSC numbers
- [x] Free JLCPCB parts wherever one exists (U7, D3, CN2, Q5/Q7, R26, R29, C24/C14)
- [x] DRC: 0 errors, 0 unconnected
- [x] Schematic updated; connections match the PCB
- [x] Gerber, BOM and CPL exported in `jlcpcb/`

## Before ordering

- [ ] Upload `jlcpcb/` files and check every part's rotation and the LED polarity in JLCPCB's placement preview
- [ ] Check the quote: 5 Extended parts, about $15 fee per order

## After the boards arrive

- [ ] Solder battery, Qi coil and JSN-SR04T wires
- [ ] Flash the current firmware and check touch wake, power latch, LEDs and battery ADC
- [ ] Test Qi charging (C24/C14 and R26/R29 values changed slightly)
- [ ] Measure current draw (needed for the battery choice in §7)
- [ ] Depth test in water

## Optional

- [ ] Rename `BLUE` to `WHITE` in `firmware/micropython/pins.py` and `boot.py`
