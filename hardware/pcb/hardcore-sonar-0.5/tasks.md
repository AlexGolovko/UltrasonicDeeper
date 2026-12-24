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
- [x] U3 replaced with the cheaper TPS63000, plus R33, R34 and C28, in the schematic
- [x] Battery divider moved from GPIO5 to GPIO1, plus C29, in the schematic
- [x] Q7's emitter joined to VBAT in the schematic (the PCB already had it)
- [x] C30 and C31 added at U8's battery output in the schematic
- [x] Old supplier fields removed (`LCSC` is the only part number), and the leftover GPIO5 label

## Before ordering

- [ ] Place and route the GPS parts, and update C2, L1 (new, larger pads) and U3 on the PCB, with R33, R34 and C28 right next to U3; route the battery divider to GPIO1 with C29 next to U2's GPIO1 pin; place C30 and C31 right next to U8's BAT pin (4); print `GPS` and `WIFI` next to the antenna sockets
- [ ] DRC again, then export new Gerber, BOM, CPL and `pcb-render.png`
- [ ] Upload `jlcpcb/` files and check every part's rotation and the LED polarity in JLCPCB's placement preview; check U1 and J1 with extra care
- [ ] Check the quote: 7 Extended parts, about $21 fee per order
- [ ] Choose and order an active GPS antenna: about 18 × 18 mm, 3.3 V, U.FL / IPEX-1 / MHF I plug

## After the boards arrive

- [ ] **First:** measure the 3.3 V rail; expect 3.2–3.45 V. Then with Wi-Fi on, at 3.0 V and 4.2 V battery input and on USB: it must stay within 3.0–3.6 V and the ESP32 must not restart
- [ ] Solder battery, Qi coil and JSN-SR04T wires
- [ ] Set `BATTERY = 1` in `firmware/micropython/pins.py`, flash the firmware and check touch wake, power latch, LEDs
- [ ] Battery reading: with Wi-Fi on, within ±0.15 V of a multimeter at 3.0, 3.7 and 4.2 V, with no calibration. On USB, GPIO1 itself is at about 2.5 V
- [ ] Test Qi charging (C24/C14 and R26/R29 values changed slightly): about 0.5 A at 3.7 V without repeated stops and restarts, and the battery ends at or below 4.25 V
- [ ] USB with the battery at 3.7 V and no Qi pad: no charging current into the battery. Unplug USB: the float keeps running
- [ ] Measure current draw (needed for the battery choice in §7)
- [ ] Depth test in water

### GPS

- [ ] Supply at U1 pin 8: 3.2–3.45 V, ripple below 50 mV with Wi-Fi on
- [ ] Serial at 115200 baud: valid messages every second, also after 10 restarts
- [ ] Outdoors, 5 cold starts: position within 60 s each time
- [ ] Antenna unplugged, then shorted: GPS reports `ANTENNA OPEN`, then `ANTENNA SHORT`, and the float keeps running
- [ ] GPS current: compare with the 52 mA estimate; zero when the float is off
- [ ] 30 minutes outdoors with the app: depth still arrives about 5 times per second

## Optional

- [ ] Rename `BLUE` to `WHITE` in `firmware/micropython/pins.py` and `boot.py`
