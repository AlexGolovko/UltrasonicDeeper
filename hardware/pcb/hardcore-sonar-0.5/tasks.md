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
- [x] TUSS4470 sonar circuit in the schematic instead of the JSN-SR04T: 22 V boost, filters, echo divider, test pads, new pin plan, one status LED
- [x] JST PH sockets BAT, QI, TEMP and SONAR in the schematic
- [x] KiCad's electrical rule check: 0 errors (the 32 older ones were wrong pin types and unmarked open pins from the EasyEDA import)
- [x] Old supplier fields removed (`LCSC` is the only part number), and the leftover GPIO5 label

## Before ordering

- [x] Place and route the sonar circuit and the four sockets, following the layout notes in [design.md](design.md#sonar); check L3's footprint; print the socket texts; remove CN2, D6, D7, R21 and R23
- [x] Place and route the GPS parts, and update C2, L1 (new, larger pads) and U3 on the PCB, with R33, R34 and C28 right next to U3; route the battery divider to GPIO1 with C29 next to U2's GPIO1 pin; place C30 and C31 right next to U8's BAT pin (4); print `GPS` and `WIFI` next to the antenna sockets
- [x] Fixes from the design review ([list](design.md#fixes-from-the-design-review)); DRC and ERC: 0 errors
- [ ] Print [`template-1to1.pdf`](template-1to1.pdf) and test the shape in the real case
- [ ] Correct the LCSC numbers of the hand-soldered sockets: BAT and QI carry a wrong one (C49661), TEMP and SONAR have none
- [ ] DRC again, then export new Gerber, BOM, CPL and `pcb-render.png`
- [ ] Upload `jlcpcb/` files and check every part's rotation and the LED polarity in JLCPCB's placement preview; check U1 and J1 with extra care
- [ ] Check the quote: 10 Extended parts, about $30 fee per order; check U9's stock again
- [ ] Order with a milled (routed) outline, not V-cut
- [ ] Buy a 10 kΩ NTC thermistor, beta 3380, on wires, for the battery temperature
- [ ] Choose the 200 kHz transducer, and buy the sockets with matching leads as a set
- [ ] Choose and order an active GPS antenna: about 18 × 18 mm, 3.3 V, U.FL / IPEX-1 / MHF I plug

## After the boards arrive

Do the first tests on a bench supply with a current limit. The battery goes in last.

- [ ] **First:** measure the 3.3 V rail; expect 3.2–3.45 V. Then with Wi-Fi on, at 3.0 V and 4.2 V battery input and on USB: it must stay within 3.0–3.6 V and the ESP32 must not restart
- [ ] Solder the four sockets and the NTC thermistor. Check the battery lead's polarity with a multimeter before plugging it in
- [ ] Flash the new TUSS4470 firmware (separate change; **not** the JSN firmware), which reads the battery on GPIO1, and check touch wake, power latch and the status LED
- [ ] Battery reading: with Wi-Fi on, within ±0.15 V of a multimeter at 3.0, 3.7 and 4.2 V, with no calibration. On USB, GPIO1 itself is at about 2.5 V
- [ ] Test Qi charging (C24/C14 and R26/R29 values changed slightly): about 0.5 A at 3.7 V without repeated stops and restarts, and the battery ends at or below 4.25 V. Check that charging stops when the NTC is cooled below 0 °C, and that U8 does not get too hot
- [ ] USB with the battery at 3.7 V and no Qi pad: no charging current into the battery. Unplug USB: the float keeps running
- [ ] Measure current draw (needed for the battery choice in §7)
- [ ] Depth test in water (needs the new firmware)

### Sonar

- [ ] 22 V at TP1 with 3.0 V and 4.2 V input, also at start-up: L3 and U10 stay cool, no restarts
- [ ] VDD at TP2: at least 3.1 V with Wi-Fi on
- [ ] The chip answers on SPI
- [ ] VDRV at TP3 follows its setting; find out whether 0xF works
- [ ] Noise at VOUT (TP4) with the transducer connected but silent, and with Wi-Fi on
- [ ] Echo from a wall of a water tank at a known distance

### GPS

- [ ] Supply at U1 pin 8: 3.2–3.45 V, ripple below 50 mV with Wi-Fi on
- [ ] Serial at 115200 baud: valid messages every second, also after 10 restarts
- [ ] Outdoors, 5 cold starts: position within 60 s each time
- [ ] Antenna unplugged, then shorted: GPS reports `ANTENNA OPEN`, then `ANTENNA SHORT`, and the float keeps running
- [ ] GPS current: compare with the 52 mA estimate; zero when the float is off
- [ ] 30 minutes outdoors with the app: depth still arrives about 5 times per second (needs the new firmware)
