# hardcore-sonar 0.5: tasks

## Done (Dec 2026)

- [x] KiCad copy of 0.4 as the starting point
- [x] Passives 1206 → 0603 with correct LCSC numbers
- [x] Free JLCPCB parts wherever one exists (U7, D3, CN2, Q5/Q7, R26, R29, C24/C14)
- [x] DRC: 0 errors, 0 unconnected
- [x] Schematic updated; connections matched the PCB (before GPS)
- [x] Gerber, BOM and CPL exported in `jlcpcb/` (before GPS, now out of date)
- [x] GPS (ATGM336H-6N-74) and C2 = 100 nF in the schematic
- [x] L1 replaced with a stronger coil (FNR4020S2R2MT) in the schematic

## Before ordering

- [ ] Place and route the GPS parts, and update C2 and L1 (new, larger pads) on the PCB; print `GPS` and `WIFI` next to the antenna sockets
- [ ] DRC again, then export new Gerber, BOM, CPL and `pcb-render.png`
- [ ] Upload `jlcpcb/` files and check every part's rotation and the LED polarity in JLCPCB's placement preview
- [ ] Check the quote: 7 Extended parts, about $21 fee per order

## After the boards arrive

- [ ] Solder battery, Qi coil and JSN-SR04T wires
- [ ] Flash the current firmware and check touch wake, power latch, LEDs and battery ADC
- [ ] Test Qi charging (C24/C14 and R26/R29 values changed slightly)
- [ ] Measure current draw (needed for the battery choice in §7)
- [ ] Depth test in water

## Optional

- [ ] Rename `BLUE` to `WHITE` in `firmware/micropython/pins.py` and `boot.py`
