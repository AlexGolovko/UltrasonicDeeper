# Plan for the TUSS4470 sonar prototype

22 December 2026, updated 24 December 2026. Part numbers, calculations and circuit rules are in [hardware-spec.md §7](hardware-spec.md#7-goal-hardware-next-generation-05--tuss4470).

## Goal

The next prototype is our own factory-assembled board that measures depth in water with a TUSS4470 and a 200 kHz transducer, and sends the whole echo to the phone. The board is `hardcore-sonar` 0.5 itself. Its schematic is drawn; the layout and the firmware are the next, separate steps.

The prototype is done when:

- Depth agrees with a weighted line from 1 m down to at least 10 m *(10 m is a proposal)*.
- The shallowest reliable reading is between 0.5 and 1 m.
- The phone shows the raw echo picture, at 5 or more pings per second *(proposal; the design aims for 10)*.
- Only wires and through-hole sockets were soldered at home.

Automatic fish marks and switching on in water are not part of this prototype. The board carries a GPS module on GPIO20 and GPIO21, but sending the position to the phone is a separate change.

## Decisions

The chip, frequency, voltages and firmware language are settled. The transducer is chosen (LH-SS200-02A), but not ordered.

| Topic | Decision | Why |
|---|---|---|
| Sonar chip | TUSS4470 (LCSC C1855776) | Gives the full echo, needs no transformer, and works in water in the [Open Echo](https://github.com/Neumi/open_echo) project |
| Board | hardcore-sonar 0.5 itself, with no way back to the JSN-SR04T | Keeps our Qi charging, touch switch, ESP32-C3 and GPS |
| Frequency | 200 kHz | Small transducer, fine detail, short blind zone |
| Transmit supply | 22 V boost, LM2733X (C80169) | One battery cell can't reliably feed Open Echo's 34 V |
| Transmit strength | Set in software, saved in ESP32 flash | The chip forgets it at power-off |
| Chip supply | 3.3 V through a ferrite bead (C1002) with 1 µF, 100 nF and 10 nF | Keeps converter noise out of the echo |
| Echo input | VOUT through 10 kΩ / 33 kΩ to GPIO3 | The chip gives up to 3.3 V, the ESP32-C3 measures up to 2.5 V |
| Firmware | Rust, `esp-idf-hal` and `esp-idf-svc` | Fast enough sampling, and the owner wants to try it |
| Assembly | JLCPCB fits all parts except four JST PH 2.0 mm through-hole sockets, which the owner solders | Simple soldering is fine and saves about $3 per socket type and order |

## Board design

The board keeps the power, Wi-Fi and GPS parts of hardcore-sonar 0.5 and adds a 22 V boost, the TUSS4470 and four sockets: `BATTERY`, `QI`, `TEMP` and `SONAR`.

```mermaid
flowchart TD
    QI["Qi charger<br>BQ51050B, coil plugs in"] --> BAT["1-cell battery<br>3.0 to 4.2 V, plugs in"]
    BAT --> SW["Power switch<br>touch, GPIO0 holds it on"]
    SW --> V33["3.3 V supply<br>TPS63000"]
    SW --> BOOST["NEW: 22 V boost<br>LM2733X"]
    V33 --> ESP["ESP32-C3"]
    V33 -->|ferrite bead| TUSS["NEW: TUSS4470"]
    BOOST -->|22 V| TUSS
    ESP -->|SPI, burst on GPIO2| TUSS
    TUSS -->|echo on GPIO3| ESP
    TUSS <-->|pulse, echo| TR["NEW: 200 kHz transducer<br>plugs in"]
    ESP -->|Wi-Fi, only after listening| PHONE["Phone"]
```

One ping takes about 100 ms at 10 pings per second. The chip sends a 0.1 ms burst, then the ESP32-C3 listens for about 27 ms, which covers 20 m. Wi-Fi sends the result in the time that is left.

| GPIO | Use |
|---|---|
| 0 | Holds the power on |
| 1 | Battery voltage |
| 2 | Burst signal to the TUSS4470 (IO2) |
| 3 | Echo from the TUSS4470 (VOUT) |
| 4 | DS18B20 water temperature |
| 5, 6, 7, 8 | SPI: SDO, SCLK, SDI, NCS |
| 9 | BOOT |
| 10 | Status LED |
| 18, 19 | USB |
| 20, 21 | GPS module |

The JSN-SR04T connector and two of the three status LEDs are removed. The filter capacitors for 200 kHz are 3.3 nF (CFLT) and 22 nF (CINN), each with a spare empty footprint beside it.

## Power

The prototype should draw about 157 to 202 mA at 3.3 V with GPS included, so eight hours needs about 1,250 to 1,600 mAh *(estimate, nothing measured)*.

| Load | Average current at 3.3 V |
|---|---|
| ESP32-C3 as Wi-Fi access point | 80 to 100 mA *(estimate from the datasheet figures below)* |
| TUSS4470, boost and bursts at 10 pings per second | 15 to 40 mA *(guess)* |
| LED, regulators, losses | about 10 mA *(guess)* |
| GPS (ATGM336H-6N-74) with active antenna | about 52 mA |

The Wi-Fi receiver takes most of it, because an access point has to listen all the time. A newer chip changes little: the C6 receives with 6 mA less than the C3.

| Datasheet value at 3.3 V, 2.4 GHz | C3 (chosen) | C6 | C61 | C5 |
|---|---|---|---|---|
| Wi-Fi receiving, HT20 | 84 mA | 78 mA | 88 mA | 87 mA (110 mA on 5 GHz) |
| Wi-Fi sending, peak, 802.11n HT20 | 276 mA | 280 mA | 285 mA | 264 mA (387 mA on 5 GHz) |
| Radio off, CPU idle at 160 MHz | 16 mA | 17 mA | 11 mA | 15 mA |
| Deep sleep | 5 µA | 7 µA | 10 µA | 12 µA |

Sources: Espressif datasheets for [C3](https://documentation.espressif.com/esp32-c3_datasheet_en.html), [C6](https://documentation.espressif.com/esp32-c6_datasheet_en.pdf), [C61](https://documentation.espressif.com/esp32-c61_datasheet_en.html) and [C5](https://documentation.espressif.com/esp32-c5_datasheet_en.html), read 22 December 2026. Sending power differs slightly between chips (16 to 18.5 dBm).

## Steps

Each step ends with a check, and the next one starts only when it passes.

1. **Settle the design.** Choose the transducer, battery, connectors and size limits. *Check: no open question below still blocks the schematic.*
2. **Try the ESP32-C3 alone.** On the XIAO board we have, run Wi-Fi, the websocket and fast sampling together in Rust. *Check: 10 blocks of 2,250 samples per second reach the phone, with none lost for 10 minutes.*
3. **Draw the schematic.** Add the sonar circuit to 0.5 in KiCad, drawn from TI's datasheet. Store the datasheets of the new parts in 0.5's `datasheets/` folder. *Check: KiCad's electrical rule check shows no new errors and every part is in stock at JLCPCB.* **Done 24 December 2026;** the whole drawing now has 0 errors.
4. **Lay out the board.** Keep the echo path short and far from the converters and the antenna. *Check: the design rule check is clean and the board fits the body in Fusion.*
5. **Order from JLCPCB.** The owner approves the price and pays. *Check: part rotations look right in the placement preview.*
6. **Test on the bench.** Measure the 3.3 V and 22 V supplies, talk to the chip over SPI, and record the noise with Wi-Fi on and off. *Check: the chip answers and Wi-Fi adds no visible false echoes.*
7. **Get the first depth.** Test in a deep tub or from a pier, then on a lake against a weighted line. *Check: the depth targets under Goal are met.*
8. **Show the echo in the app.** Extend the message format in the firmware, Android app and cloud together. *Check: the echo picture scrolls live and old depth readings still work.*

Step 2 needs no new hardware, so it can run while the transducer is being sourced. Fish marks come after step 8, using recorded echoes.

## Open questions

The transducer fit, battery and size limits should be settled before the board is ordered; the transducer matters most. The tasks for choosing the transducer, battery and Qi coil are in the [0.5 task list](pcb/hardcore-sonar-0.5/tasks.md#choose-the-parts-before-ordering).

- [x] **Which transducer?** The LH-SS200-02A, the 200 kHz "Cheap Bathymetry" type of about €25 from the Open Echo list (owner, 25 December 2026).
- [ ] **Does the transducer fit?** Its size, weight and maximum voltage are not known yet, and it most likely needs a new case bottom. Next: the questions to the seller in the [0.5 task list](pcb/hardcore-sonar-0.5/tasks.md#sonar-transducer).
- [ ] **How big is the battery?** Eight hours needs about 1,250 to 1,600 mAh. This is an estimate; measuring the current of the 0.4 board would settle it.
- [ ] **Are 60 g and 70 mm the right limits?** Both are proposals. A 30 g transducer alone uses half the weight.
- [x] **Which connectors?** JST PH 2.0 mm through-hole sockets, soldered at home (owner, 24 December 2026).
- [x] **Do we want a 40 kHz test with the old JSN-SR04T probe?** No. The board has no jumpers for it, only empty spare footprints.
- [ ] **What does the echo message look like?** One ping is about 2.2 KB. This can wait until step 8.

## Risks

The biggest risk is electrical noise hiding weak echoes. Nothing in this design has been tested on hardware yet.

| Risk | What we do about it |
|---|---|
| Wi-Fi or the converters add noise to the echo | Send data only after listening, filter the chip supply, compare several pings, measure in step 6 |
| No light 200 kHz transducer can be bought | Ask suppliers before ordering the board; a bare disc sealed in epoxy is the last resort, because it needs experiments |
| The transducer rings too long to see 0.5 m | Lower the transmit strength in shallow water; accept 1 m if needed |
| 22 V sags when the battery is nearly empty | At 3.0 V the boost is at its guaranteed limit, so run a lower transmit voltage or switch off earlier |
| The parts don't fit on 0.5 | Use the space of the removed JSN-SR04T connector and the bottom side; check early in step 4 |
| JLCPCB's fees add up | About $30 per order for 10 Extended parts, at $3 each *(calculated)*. The other parts were already swapped for free ones |
| Open Echo has no licence file | The circuit is drawn from TI's datasheet; Open Echo was only used to compare |
| First project in Rust | Step 2 finds problems before any money is spent on the board |
