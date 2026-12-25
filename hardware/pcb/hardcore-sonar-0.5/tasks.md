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

## Choose the parts (before ordering)

Choose all three before ordering the board: each one can change parts on it. They share one case (Ø70 mm) and one weight target (60 g for the whole float, a proposal), so check them together at the end.

### Battery

Chosen (owner, 25 December 2026): **one protected 103450 LiPo pack, 2000 mAh, about 50 × 34 × 10 mm**, in a new, deeper case. **The battery goes under the board**, as low as possible, so that the float stays upright.

| Pack, lying flat under the board | Today's case *(calculated from `Deeper.stl`, no transducer)* | Use |
|---|---|---|
| **103450**, 50 × 34 × 10 mm, 2000 mAh | Does not fit | **Main choice**, needs the new case. Bench tests outside the case can start with it |
| **103040**, 40 × 30 × 10 mm, about 1200 mAh *(from memory)* | Fits below the sockets, about 2.5 mm to spare | **Fallback** for today's case. Leaves about 9 mm below it, so only a much smaller transducer fits. About 4.5–6 h with a 20 % reserve *(estimate)*, less than the 8 h goal |
| 40 × 40 × 10 mm | Does not fit: about 2 mm too thick, because the sockets hang 4.8 mm below the board | Rejected |

Why 2000 mAh: 8 hours needs about 1270–1640 mAh, or 1600–2050 mAh with a 20 % reserve for age, cold and early switch-off *(estimate, no current measured yet)*.

**The new case** needs about 46 mm plus some clearance under the board, at least 22 mm more than today's 24 mm: sockets 4.8 mm, battery 10 mm, transducer about 31 mm *(unconfirmed)*. The transducer sits at the bottom with the battery directly above it. It can be a little less if the transducer sticks out through the bottom.

- [ ] **Ask the seller** of the 103450 pack to confirm:
  - Protection board (PCM) inside. The board has no low-battery cutoff of its own
  - Allowed charge current of at least 0.5 A. If it is lower, R26 on the board must be larger
  - Allowed discharge current, of the cell and its protection board, of at least 1 A *(assumption: covers Wi-Fi peaks and the 22 V supply)*
  - 2-pin PH 2.0 mm plug. Many 103450 packs have three wires or another plug
  - Real size with the protection board, and weight

  *Done when:* model, size, weight, capacity, both current limits and price are written in [design.md](design.md#sockets), and R26 is confirmed or changed.
- [ ] **Buy one pack.** Check its polarity with a multimeter before the first connection. *Done when:* it is here, and its real size and weight are measured and written in design.md.
- [ ] **Confirm the capacity** once the current of the 0.5 board is measured. *Done when:* the measured current gives at least 8 h with reserve, or another pack is chosen.
- [ ] **Plan its place in the new case:** under the board, with room for the leads, for some swelling and for the NTC thermistor taped to it. *Done when:* the new case model has this space.

### Sonar transducer

Chosen (owner, 25 December 2026): **LH-SS200-02A** from Wuxi Lianhui Ultrasonic, the "Cheap Bathymetry" type of about €25 on the Open Echo list ([Alibaba listing](https://www.alibaba.com/product-detail/Range-customization-lakes-river-surveys-no_1600829423846.html); values in the [options table](../../hardware-spec.md#transducer-options)). Its 200 kHz matches C32 and C34, so no part on the board changes.

**It most likely does not fit today's case.** We have no datasheet for it. The BBDM-200K-UW has the same published values and may be the same product *(guess)*; [its datasheet](https://pdf.directindustry.com/pdf/deep-minds-ultrasonic/bbdm-200k-uw/4621584-1159029.html) shows Ø42 mm (Ø36 mm front lip, 3 mm deep) and 31 mm height. The recess in the case is Ø22.2 mm, the inner floor is flat only to Ø32.6 mm, and about 24 mm is free under the board in the centre.

- [ ] **Ask the seller**, Wuxi Lianhui, by email or the contact form on [their site](https://www.ultrasensor.cn/). No request for a smaller version or a short cable; we shorten the cable ourselves:
  - Datasheet with a size drawing
  - Weight without the cable. The BBDM datasheet says 30 g, which looks low for this size *(estimate)*; the whole float should weigh 60 g
  - Maximum voltage in short bursts. Ours is up to 40 V peak to peak
  - Shortest depth it can measure. The goal is 0.5 m
  - Capacitance. The listing says 1500 pF, but the measurement in the BBDM datasheet shows about 3200 pF
  - Are both signal wires separate from the cable shield? The board drives both
  - Is it waterproof for permanent use under water: IP rating or maximum depth?
  - Price for one piece with shipping to Ukraine

  *Done when:* the answers are written in the options table, and the voltage and wires suit the board.
- [ ] **Buy one piece**, after the answers. The board does not have to be ordered for this. The first water tests can be done with it outside the case, on its cable. *Done when:* it is here, and its real size, weight without cable and capacitance are measured and written in the options table.
- [ ] **Decide about the float** once the real size and weight are known: a new case bottom around this part, or a smaller transducer (up to Ø22 mm fits today's recess, with a wider beam of about 20°). *Done when:* the decision is written here. With a new bottom, the joint between transducer and case must be sealed by us (O-ring or glue) and tested for leaks.

### Qi coil

- [ ] **Choose the Qi receiver coil.** Needs:
  - A **receiver** coil with ferrite backing and two bare leads. Not a ready-made receiver module: the charger chip (U8) is already on the board
  - Inductance of about 14 µH, both in free air and on a charging pad *(calculated from the capacitors on the board)*. The BQ51050B datasheet allows about 12.6–17 µH on the pad and 11.6–17 µH in free air. Outside that, C9, C22 and C23 (first value) or C14 and C24 (second value) must change
  - Carries the charging power without getting hot: 0.5 A into the battery, about 2 W. Low resistance is better; TI's example coil has 0.19 Ω
  - Fits inside the top of the case, against the 1.25 mm wall, ferrite side towards the board. **The wall is curved:** a flat Ø40 mm coil would sit about 6.5 mm from the wall in the middle *(calculated for a plain sphere)*. Measure this gap in the real case; a smaller coil sits closer
  - Leaves room for the Wi-Fi and GPS antennas beside it. The ferrite must not cover them

  The coil used with 0.4 came from a cheap phone Qi charger. Measure it first; it may be good enough.

  **Candidates (25 Dec 2026, none chosen yet).** The final choice is made after checking the prototype (owner's decision). Prices are for one piece without shipping, taken from search results and not checked on the live pages. "Gap" is the distance to the inside of the top wall, *calculated* from the case model `Deeper.stl`.

  | Coil | Inductance (free air) | Resistance | Size | Gap | Price |
  |---|---|---|---|---|---|
  | [TDK WR303050-15F5-G](https://www.lcsc.com/product-detail/C6604986.html) (LCSC C6604986) | 12.3 µH | 0.41 Ω | 30 × 30 × 1 mm | 0–2.4 mm, depends on how round the corners are | $1.28, $2.25 or $6.10: LCSC pages disagree, also on stock (393 or 0) |
  | [Ferrite coil, Alibaba](https://www.alibaba.com/showroom/qi-ferrite-sheet-coil-charge.html) (Taidacent) | 12 or 14 µH | unknown | unknown | unknown | $0.68–1.08, minimum 12 pieces |
  | [RX2500 / RX2941, AliExpress](https://www.aliexpress.us/item/3256805727777854.html) | 12 or 13 µH | unknown | unknown | unknown | $3.56 |
  | [Two receiver coils in the LCSC list](https://www.lcsc.com/category/1182.html), part numbers not confirmed | 12 and 13 µH | 0.2 Ω | unknown | unknown | $3.25 and $3.83 |
  | [Würth 760308103215](https://www.we-online.com/en/components/products/category/461410) | 14.3 µH | 0.19 Ω | 48 × 32 × 1 mm | about 7–11.5 mm: too big for the top | not found |
  | [Würth 760308103204](https://www.we-online.com/en/components/products/category/461410) | 16.7 µH, close to the 17 µH limit | 0.43 Ω | 38 × 30 × 0.8 mm | not calculated | not found |

  Ask the seller where a value is unknown: inductance with the ferrite attached, resistance, size (up to Ø34 mm or 30 × 30 mm lies almost flat against the top), rated current (at least 1 A) and bare wires.

  *Done when:* model, size, inductance and resistance are written in [design.md](design.md#sockets), the capacitors are confirmed or changed, and the coil has been held in the real case to check the gap.

### All three together

- [ ] Put paper or cardboard models of all three into the case with the printed [`template-1to1.pdf`](template-1to1.pdf), and add up the weight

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
- [ ] Buy the four JST PH sockets with matching leads as a set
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
