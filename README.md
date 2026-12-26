# UltrasonicDeeper — DIY fishing sonar

A small floating depth finder for fishing. An ESP32 inside a sealed, wirelessly charged float measures water depth with an ultrasonic sensor and streams it over its own Wi-Fi. An Android app adds GPS, stores every reading and draws a live depth view and a depth map over offline OpenStreetMap tiles.

> Built 2020 – 2024 (last activity Oct–Nov 2024). This page is the single knowledge base for the project: hardware, firmware, app, cloud, enclosure, decisions and open questions.

**Contents:** [Status](#status) · [Architecture](#architecture) · [Hardware](#hardware) · [Sensors](#sensors--depth-measurement) · [Firmware](#firmware) · [Android app](#android-app) · [Cloud](#cloud-fishing-trips) · [Enclosure](#enclosure) · [Vision](#vision-target-product) · [Decisions](#key-decisions) · [Timeline](#timeline) · [Layout](#repository-layout) · [Where things live](#where-things-live) · [Open questions](#open-questions--next-steps) · [Quick start](#quick-start)

---

## Status

| Part | State | Notes |
|---|---|---|
| Float v1 (XIAO ESP32-C3 + JSN-SR04T) | ✅ Works | Streams depth / battery / temperature ~5×/s, 0–37 m |
| Android app v0.6.1 | ✅ Works | Live depth, depth map, offline tiles, Room storage |
| Enclosure (FreeCAD, Ø70 mm, Qi) | ✅ Printed | Newest STLs + G-code for Ender-3 V2 |
| Own PCB `hardcore-sonar` 0.4 | ✅ Baseline | Last working board (owner's memory); export in `hardware/pcb/hardcore-sonar-0.4/`. GPS drawn but not wired |
| Own PCB `hardcore-sonar` 0.5 | 🟡 Draft | Schematic has the TUSS4470 sonar chip instead of the JSN-SR04T, GPS, the cheaper 3.3 V regulator, battery measurement on GPIO1, a battery temperature sensor for charging and reversed-battery protection. Parts are placed and routed on two layers; the fit test in the case and the order files are still to do. **Needs new firmware; do not flash the JSN firmware on it** |
| PGA460 + 58 kHz transducer | 🟡 Prototype | UART talks to ESP32-C3; no depth reading in water. Dropped in favour of TUSS4470 (Dec 2026) |
| On-float GPS (`gps.py`) | 🟡 Started | NMEA parser in `firmware/micropython/`, not wired into the firmware |
| Cloud trips (`cloud/`) | 🟡 Not deployed | Backend + web app in the repo, run on localhost only |
| Fusion 360 body "Deeper" | ✅ Saved | Spherical float, Apr 2024; exported to `hardware/enclosure/fusion/` |

---

## Architecture

```mermaid
flowchart LR
    subgraph Float["Float (sealed, Qi charging)"]
        S[Ultrasonic sensor<br/>JSN-SR04T-2.0] -->|TRIG/ECHO| MCU[XIAO ESP32-C3<br/>MicroPython 1.20]
        T[DS18B20<br/>water temp] -->|OneWire| MCU
        B[Battery 2×18650<br/>ADC divider] --> MCU
    end
    MCU -->|"Wi-Fi AP 'sonar'<br/>ws://192.168.4.1:5000/sonar"| APP
    subgraph Phone["Android phone"]
        APP[Sonar app<br/>Kotlin + Compose] --> DB[(Room DB<br/>trips + readings)]
        GPS[Phone GPS] --> APP
        APP --> MAP[osmdroid map<br/>offline tiles]
    end
    APP -.->|"sync (WIP)<br/>/auth/login, /trips"| CLOUD[TripService<br/>Spring Boot + MongoDB]
    CLOUD -.-> WEB[TripServiceFrontend<br/>Angular + Leaflet]
```

**Data contract (float → app),** one JSON text frame every ~200 ms:

```json
{"status": "200", "depth": "3.42", "battery": "3.95", "temperature": "14.5"}
```

| Field | Meaning |
|---|---|
| `status` | `200` = valid reading. 0.4: `300` = failed (no echo, or deeper than 37 m). 0.5: `404` = no echo, `500` = sonar is broken |
| `depth` | metres |
| `battery` | volts (cell voltage) |
| `temperature` | °C from DS18B20; `-273` = sensor not found |
| `latitude`, `longitude` | only 0.5: the float's own GPS position; left out without a fix |
| `echo` | only 0.5: the echo strength over 50 m, one byte per 36 µs, Base64; left out with `500` |

Full description for 0.5 (AsyncAPI), with `/raw` (all samples, for tuning) and `/logs`: [`docs/sonar-api.yaml`](docs/sonar-api.yaml). The app does not use `404`, `500`, the position or the echo yet.

The float is a dumb sensor that only **pushes**. The phone does GPS, storage, maps and UI.

---

## Hardware

Full hardware specification (BOMs, GPIO maps, power path, PGA460 board, goal hardware, findings): [`hardware/hardware-spec.md`](hardware/hardware-spec.md).

### Board lineage

| Gen | When | MCU | Sensor | Power | Source |
|---|---|---|---|---|---|
| v0.1 | 2020 | WeMos D1 mini (ESP8266) | HC-SR04 (air only) | TP4056 + one 18650 | Fritzing `Sonar.fzz` (git history) |
| `sonar` PCB | Oct 2021 | WEMOS D1 mini Pro → XIAO ESP32-C3 | JSN-SR04T-2.0, DS18B20 | 18650, IRLML MOSFETs | EasyEDA "sonar"; Gerbers in [`hardware/pcb/`](hardware/pcb/) |
| ESP-C3 | Oct 2022 | Ai-Thinker ESP-C3-32S / ESP-C3-12F | JSN-SR04T | — | issue #29 |
| `sonar ESP32C#` v1–2.1 | 2023 | XIAO ESP32-C3 / ESP32-C3-MINI-1U | JSN-SR04T | MAX40200 ideal diode, AUIRF7343Q | EasyEDA |
| `hardcore-sonar` 0.2–0.3 | Aug 2023 – Apr 2024 | ESP32-C3-MINI-1U-H4 | JSN-SR04T | TPS63001 buck-boost, TP4056, **BQ51050B Qi** | EasyEDA |
| `hardcore-sonar` 0.4 | Apr 2024 | ESP32-C3-WROOM-02U-N4 | JSN-SR04T | TPS63001, BQ51050B, 1 Li-ion cell | EasyEDA; **u-blox SAM-M10Q GPS** in schematic but not wired or placed yet |
| PGA-460 prototype | Jan 2023 – Nov 2024 | (ESP32-C3 via UART) | **TI PGA460-Q1 + Murata MA58MF14-7N (58 kHz)** + Würth 750317161 transformer | — | EasyEDA |

Common across 2023+ boards: capacitive touch button (TTP223B module / TTP233H IC) instead of a mechanical switch, AUIRF7343Q dual MOSFET as the soft power switch (touch turns on, GPIO0 holds, firmware releases), RGB status LED, HY2.0-4P sensor connector. 0.5 differs: two single MOSFETs, one red status LED and JST PH sockets.

### Current pinout (`firmware/micropython/pins.py`, matches `hardcore-sonar` 0.4)

| Function | GPIO |
|---|---|
| Ultrasonic TRIG / ECHO | 3 / 4 |
| Battery ADC (×2 divider) | 5 |
| DS18B20 OneWire | 0 (clashes with the power latch; 0.4 has no DS18B20) |
| LED blue / green / red | 10 / 6 / 7 |
| D0 (power latch) | 0 |
| GPS / PGA460 UART1 TX / RX | 21 / 20 |

### Battery

2 × 1800 mAh = 3600 mAh ≈ **20 h** runtime. Only the 4.2 → 3.4 V range is usable because of a XIAO ESP32-C3 quirk (issue #48). ADC: 11 dB attenuation, ×2 divider, correction factor `0.9237`.

---

## Sensors & depth measurement

**JSN-SR04T-2.0** (named "A19" in code: `sonicSensorA19.py`) is a waterproof car-parking module used through the hull.

```
depth = 1482.7 m/s × echo_time / 2        # speed of sound in water
air   = (331.5 + 0.6·T) × echo_time / 2   # air test mode
```

- 20 µs trigger pulse, `machine.time_pulse_us` with a 60 ms timeout.
- Valid range 0 – 37 m; outside → `status 300`.
- `precise_depth()` takes 3 readings and rejects the set if any pair differs by > 3 m (issue #7).
- The app ignores a new point if depth is within ±0.1 m and position within ±0.00001° of an existing one.

**PGA460 path (2023 – 2024).** TI PGA460-Q1 ultrasonic signal processor driving a Murata MA58MF14-7N 58 kHz transducer through a transformer. Its narrower beam and real echo processing promise better depth and possibly bottom profiling. Talks UART at 115200 baud with 2 stop bits. Code:
- MicroPython experiments: [`firmware/pga460/`](firmware/pga460/) (register read, EEPROM bulk write, distance read).
- C++: fork [AlexGolovko/PGA460-ESP32_Library](https://github.com/AlexGolovko/PGA460-ESP32_Library) with an "Adapt to ESP32-C3" commit (Oct 2024).

---

## Firmware

### Rust, for `hardcore-sonar` 0.5

Folder [`firmware/rust/`](firmware/rust/), target **ESP32-C3, Rust on ESP-IDF 5.5**. It builds, but has not run on a board yet (Dec 2026). It has Wi-Fi `sonar`, the same websocket `/sonar`, depth and echo from the TUSS4470, battery, water temperature, GPS position, and full logs over USB and `ws://192.168.4.1:5000/logs`. It switches the float off after 10 minutes without a client, or at 3.2 V *(assumption)*.

Files and commands: [`firmware/CLAUDE.md`](firmware/CLAUDE.md).

### MicroPython, for 0.4 and the XIAO float

Folder [`firmware/micropython/`](firmware/micropython/), target **XIAO ESP32-C3, MicroPython 1.20**.

| File | Role |
|---|---|
| `boot.py` | Creates Wi-Fi AP `sonar`, sets CPU 160 MHz |
| `main.py` → `microdot_async_runner.py` | Microdot async server, websocket `/sonar` on port 5000, pushes JSON every 200 ms |
| `sonicSensorA19.py` | TRIG/ECHO timing, depth calculation |
| `deeper.py` | Range check, 3-sample filter |
| `battery.py` | ADC battery voltage; pin set by `BATTERY` in `pins.py` (5 = XIAO, 1 = `hardcore-sonar` 0.5) |
| `thermometer.py` | DS18B20 |
| `switcher.py` | No client for ~10 min → pulls D0 low and resets (power off) |
| `store.py` | Shared state |
| `runner.py` | Old sync loop (dead code, has a typo) |
| `gps.py` | NMEA `$GPGGA` parser on UART1 (not used by `main.py` yet) |

Flash and upload: see [Quick start](#quick-start).

---

## Android app

Folder [`mobile/android/`](mobile/android/), package `com.gmail.golovkobalak.sonar`, **v0.6.1**, Kotlin + Jetpack Compose, minSdk 30.

| Screen | What it does |
|---|---|
| `MainActivity` | Entry, session id |
| `DeeperActivity` | Live depth canvas, markers, legend |
| `MapActivity` | osmdroid map, offline tile download with progress/cancel, depth markers |
| `DashboardActivity` | Fishing trips, login, cloud sync (WIP) |

- **Storage (Room):** `TripEntity(sessionId, date)` 1:N `SonarDataEntity(depth, battery, temperature, time, lat, lon, alt, accuracy, tripId)`.
- **Networking:** OkHttp websocket with 1 s auto-reconnect.
- **Build config:** release `SONAR_URL=ws://192.168.4.1:5000/sonar`; `CLOUD_URL=http://10.0.2.2:8080` (emulator localhost, not a real server yet).
- **CI/CD:** [`.github/workflows/UltrasonicSonar.yaml`](.github/workflows/UltrasonicSonar.yaml) builds, runs tests and SonarCloud (`alexgolovko_Android_DeepMapper`), then pushes a signed APK to **Firebase App Distribution** (project `ultrasonicdeeper`, group `first-squad`). Firebase is used for distribution only. No database, and old releases have expired.

---

## Cloud (fishing trips)

Folder [`cloud/`](cloud/), Feb – Apr 2024, **localhost only, never deployed**. Copied in Dec 2026 from the original repos (history stays there); secret config files were left out.

- **`cloud/trip-service/`** (from [AlexGolovko/TripService](https://github.com/AlexGolovko/TripService)): Spring Boot 3.2 (Java), MongoDB, Spring Security + JWT cookie, OpenAPI. Model: `User 1:N Trip 1:N SonarData`. Dockerfile targets AWS DocumentDB (RDS CA bundle).
- **`cloud/web/`** (from TripServiceFrontend): Angular 17, login/signup, trips dashboard, Leaflet map of readings. `npm start` proxies to the backend on `:8080`.
- **`cloud/tile-service/`**: empty stub for an offline-map tile cache (issue #52).
- An earlier Angular attempt with Google OAuth2 (TripUiService) was dropped and is not in the repo.

---

## Enclosure

Folder [`hardware/enclosure/freecad/`](hardware/enclosure/freecad/), designed in **FreeCAD**.

| File | Notes |
|---|---|
| `marshal_law_esp32PC3/esp32c3.FCStd` | Newest case for ESP32-C3 board (Nov 2023) |
| `esp32c3-bottom.stl`, `esp32c3-up.stl`, `…pcbHolder.dxf`, `CE3E3V2_esp32c3-bottom.gcode` | Print files, Ender-3 V2 |
| `UpPart.FCStd`, `DownPart.FCStd`, `downPartWIthThreatedInsert*.{FCStd,stl}` | Earlier two-part body with threaded insert |
| `zeroDotOnw.stl` | First simple body |

Design rules learned: Ø70 mm (down from 65 mm target / 100 g), **1.25 mm wall** under the Qi coil so wireless charging works through it, model adapted to the "christ pcb" in Oct 2023.

### Fusion 360: "Deeper" (newest body, Apr 2024)

The latest enclosure is a **spherical float** designed in Autodesk Fusion 360. It has a flat opening at the bottom for the transducer and a side loop for a tether line. The bounding box is about 74.5 × 70 × 61 mm (Ø70 mm sphere plus the loop).

| File | Notes |
|---|---|
| `fusion/Deeper.f3d` | Fusion Archive: full editable design with history |
| `fusion/Deeper.stl` | Print-ready mesh, 24,818 triangles |

The source lives in Autodesk hub "deep mapper" (Hub ID `gmail3765917`), project "Admin Project". That hub was locked for inactivity on 21 Oct 2026 and restored by Autodesk support on 17 Dec 2026. Open Fusion at least once a year to keep it active, and keep the exports here as the backup.

---

## Vision (target product)

Set by the owner in Dec 2026. Every new feature should say which of these goals it moves forward.

**Float (sonar)**
- High-frequency transducer with real echo processing (full echo envelope, not only time of flight), so the app can show fish and bottom structure. Current path: TI TUSS4470 + a 200 kHz water transducer (LH-SS200-02A chosen, not ordered yet).
- Wireless (Qi) charging, sealed case.
- As light as possible, so it can be cast with a feeder rod.
- At least 8 h on one charge.
- Battery level saved with every reading, so it appears in trip history.
- GPS on board (ATGM336H-6N-74, in the `hardcore-sonar` 0.5 schematic).
- Switches on by itself when it is put in water.

**Mobile app**
- Android and iPhone.
- Views: depth map, echo view, fish view, bottom structure view.
- Offline maps.
- Trips recorded locally and synced to the web app automatically.

**Web app**
- Your own trips.
- Other users' data only as merged depth maps, never as their trips, so nobody's tracks or spots can be traced back to them.
- In rarely visited places, show data only where several users have contributed, so a single person's spot is not revealed.

### Gap from today

| Goal | Today | Gap |
|---|---|---|
| Echo processing | JSN-SR04T, time of flight only; TUSS4470 in the 0.5 schematic | New firmware, TUSS4470 depth in water, then echo data over the websocket |
| Light enough to cast | 2 × 18650 (~90 g of cells alone) | 8 h needs far less: smaller LiPo, smaller board and case |
| 8 h per charge | ~20 h on 3600 mAh | Already met; room to shrink the battery |
| Battery in history | Sent live, stored per reading in Room | Show it in trip history views |
| GPS on board | Phone GPS; `gps.py` parser only; ATGM336H-6N-74 on the routed 0.5 board | Build 0.5, then firmware |
| Water switch-on | Manual (touch button) | Design needed: water-contact pads or capacitive sensing *(idea, not checked)* |
| iPhone | Android only (Kotlin + Compose) | Build a separate Swift app, live depth first |
| Echo / fish / bottom views | Depth only | Needs echo data first |
| Auto sync | Manual, localhost backend | Deploy TripService, background sync |
| Shared anonymous maps | None | Aggregation + privacy threshold in TripService |

### Suggested order

1. `tuss4470-first-depth`: one TUSS4470 depth reading in water, on `hardcore-sonar` 0.5 (schematic and layout done; fit test, order and firmware next; unblocks everything echo-related).
2. `stream-echo-profile`: send the TUSS4470 echo envelope alongside depth (extends the `sonar-stream` spec).
3. `onboard-gps`: ATGM336H-6N-74 GPS module on `hardcore-sonar` 0.5 (schematic and layout done). The Rust firmware sends the position; using it in the app is a separate change.
4. `light-float`: battery and case sized for 8 h and casting weight; water switch-on.
5. `echo-views`: echo, fish and bottom structure views in the app.
6. `trip-sync`: deploy TripService and sync trips automatically.
7. `shared-depth-maps`: anonymous merged maps with a minimum-contributors rule.
8. `ios-live-depth`: first iPhone app, live depth only. Tested with a [fake float](mobile/ios/README.md#fake-float) until a board exists.

---

## Key decisions

| Decision | Why | Ref |
|---|---|---|
| Phone is the screen; float is a dumb sensor | Small, cheap float; phone gives GPS, storage, maps | — |
| Float is its own Wi-Fi AP | Works on a lake with no internet | — |
| Don't auto-connect phone Wi-Fi | Android versions behave differently | #12 |
| Websocket **push**, no request/response | Simpler, lower latency | #36 |
| MQTT tried and **rejected** | "not sync and stable enough" | #36 |
| WebView + Angular → native Compose | Hybrid bridge (JS↔Java, then local REST) too complex | #11, #24, #33 |
| Java → Kotlin | "for increasing fun of this project" | #27 |
| ESP8266 → ESP32-C3 → XIAO | Size, power, newer MicroPython | #29 |
| Qi charging + sealed case | Waterproofing without connectors | #35 |
| Explore PGA460 + 58 kHz transducer | JSN-SR04T is an air-parking sensor; want real sonar quality | EasyEDA |
| 0.5 = 0.4 with JLCPCB Basic parts, 1206 → 0603 | Next prototype is assembled by JLCPCB from stock; Basic parts avoid Extended fees (owner, Dec 2026) | `hardware/pcb/hardcore-sonar-0.5/` |
| 0.5 uses free parts wherever one exists: U7 → AO3400A + AO3401A, RGB LED → one red LED, R26/R29/C24 → nearest free values, MMBT3906 | Owner asked for parts without the Extended fee (Dec 2026); cuts fee parts from 13 to 5 (10 with GPS and the TUSS4470). ESP32-C3, 3.3 V regulator + inductor, TTP233H and BQ51050B have no free alternative | `hardware/pcb/hardcore-sonar-0.5/proposal.md` |
| Keep ESP32-C3, 3.3 V buck-boost regulator + L1, TTP233H and BQ51050B on 0.5 (pay ~$15 Extended fee, ~$30 with GPS and the TUSS4470) | Free workarounds (LDO, water switch, Qi module + TP4054) cost battery time, need case contacts or hand soldering; owner prefers JLCPCB-assembled board, Dec 2026 | `hardware/pcb/hardcore-sonar-0.5/proposal.md` |
| 3.3 V regulator on 0.5: **TPS63000** + 2 resistors + 1 capacitor, instead of TPS63001 | Same chip and package at half the price ($0.83 vs $1.62); the small parts are free. An LDO was rejected: its output sags as the battery empties (owner, Dec 2026) | `hardware/pcb/hardcore-sonar-0.5/design.md` |
| Battery voltage on 0.5: the ESP32-C3's own ADC on **GPIO1** + 100 nF, no fuel gauge chip, no calibration per board | GPIO5 is on ADC2, which Espressif no longer supports on the C3. A MAX17048 is an Extended part (~$3 per order + $1.95 each), and 4–5 battery bars are enough (owner, Dec 2026). Firmware: set `BATTERY = 1` in `pins.py` for 0.5. Routed, not tested | `hardware/pcb/hardcore-sonar-0.5/design.md` |
| Qi charger output on 0.5: C30 1 µF + C31 100 nF at U8's BAT pin | The BQ51050B datasheet lists them and 0.4 has none. Both parts are already on the board, so no new fee (Dec 2026). Routed, not tested | `hardware/pcb/hardcore-sonar-0.5/design.md` |
| 0.5 schematic: `LCSC` is the only part number of the JLCPCB-fitted parts brought over from 0.4 | Old supplier fields named other parts than the ones ordered (Dec 2026) | `hardware/pcb/hardcore-sonar-0.5/kicad/` |
| GPS module: **ATGM336H-6N-74** on 0.5, instead of u-blox SAM-M10Q | About $3 instead of $19, in stock at JLCPCB, runs from the existing 3.3 V rail. Added straight to the 0.5 draft, without a trial module (owner, Dec 2026) | `hardware/pcb/hardcore-sonar-0.5/design.md` |
| PCB work moves from EasyEDA to KiCad; 0.4 converted with KiCad 9 | KiCad files are text, so changes can be diffed, checked (ERC/DRC) and edited with Claude from the command line (Dec 2026) | `hardware/pcb/hardcore-sonar-0.4/kicad/` |
| Next board is assembled by the fab; only wires and through-hole sockets are soldered at home | Hand assembly of 0.4 was too much work, but simple soldering is fine and saves fees (owner, Dec 2026) | — |
| 0.5 gets the **TUSS4470 instead of the JSN-SR04T**, with no fallback; CN2 is gone | One board instead of a copy, and the sonar chip needs the JSN's and two LEDs' pins. Adds three fee parts, ~$9 per order. Schematic only, not tested (owner, Dec 2026) | [0.5 design](hardware/pcb/hardcore-sonar-0.5/design.md#sonar) |
| Battery, Qi coil, temperature probe and transducer plug into **JST PH 2.0 mm** through-hole sockets on 0.5 | Small, sold with ready-made leads, no JLCPCB fee. The battery and coil plugs fit each other's socket, so read the warnings (owner, Dec 2026) | [0.5 design](hardware/pcb/hardcore-sonar-0.5/design.md#sockets) |
| 0.5 design review: battery temperature sensor on wires, reversed-battery protection, power hold during a restart, 100 pF on the echo line, more distance and ground around echo and high-voltage lines | Found by checking the design before ordering. No new fee; not tested (owner, Dec 2026) | [0.5 design](hardware/pcb/hardcore-sonar-0.5/design.md#fixes-from-the-design-review) |
| `hardcore-sonar` 0.4 is the hardware baseline; its EasyEDA export lives in git | Last working board; EasyEDA is a private cloud account, git keeps a copy (Dec 2026) | [hardware spec](hardware/hardware-spec.md) |
| Datasheets live in each board folder (`hardware/pcb/<board>/datasheets/`): 0.4 has all complex parts, later versions only the new ones | One source of truth per board version. PDFs stay on the Mac and out of git, because the repo is public and the documents are copyrighted; git tracks the list, links, revisions and checksums (owner, Dec 2026) | [0.4](hardware/pcb/hardcore-sonar-0.4/datasheets/README.md), [0.5](hardware/pcb/hardcore-sonar-0.5/datasheets/README.md) |
| Two separate apps, Swift for iPhone and Kotlin for Android, with no shared code. iPhone first | Simple to start, and the owner has an iPhone but no Android test phone. Cost: features are written twice (owner, Dec 2026) | [`mobile/ios/`](mobile/ios/README.md) |
| Sonar chip: **TUSS4470** instead of PGA460 (replaces "next generation = 0.4 + PGA460") | Full analogue echo instead of 128 points per ping, no transformer, better JLCPCB stock, and shown to work in water by Open Echo. Costs more ESP32 pins (about 6) and more firmware. The circuit goes straight onto our own board, no Open Echo shield (owner, Dec 2026) | [Open Echo](https://github.com/Neumi/open_echo), [spec §7](hardware/hardware-spec.md#7-goal-hardware-next-generation-05--tuss4470) |
| Sonar firmware in **Rust** (`esp-idf-svc`, on top of ESP-IDF), replacing MicroPython on the TUSS4470 board | MicroPython 1.20 has no fast (DMA) ADC. The owner wants to try Rust, and strict compiler errors help an AI agent check its work. `esp-hal` has no DMA ADC on the C3 yet (owner, Dec 2026) | [spec §7](hardware/hardware-spec.md#7-goal-hardware-next-generation-05--tuss4470) |

---

## Timeline

| When | Milestone |
|---|---|
| Apr 2020 | Start: D1 mini + HC-SR04, socket/JSON API, WebView app |
| Jul 2020 | v0.2: temperature, GPS, depth limits |
| Sep 2020 | CI + Firebase App Distribution; Angular UI |
| Oct 2020 | First stable release, map view |
| Nov 2020 – Jan 2021 | Websocket link; fragments |
| Mar – May 2021 | Canvas map, cached tiles, path + depth view |
| Oct – Nov 2021 | Logcat capture, MicroPython 1.17, **first PCB (EasyEDA)**, first 3D body |
| Sep – Oct 2022 | Local REST bridge, SonarCloud, Angular 14, Kotlin, **ESP32-C3** |
| Nov 2022 – Jul 2023 | MQTT → HTTP → ws on Android → **ws server on ESP32 (Microdot)**; v0.5 |
| Aug – Oct 2023 | **Native Compose app**, Room, osmdroid; Ø70 mm Qi body; `hardcore-sonar` PCB |
| Feb – Apr 2024 | TripService cloud + web; trips & login in app; `hardcore-sonar` 0.4 with GPS |
| Oct – Nov 2024 | **PGA460** UART bring-up on ESP32-C3 (last activity) |

---

## Repository layout

```
UltrasonicDeeper/
├── README.md                 this page
├── docs/
│   ├── sonar-api.yaml        float → app contract (AsyncAPI)
│   └── api-check/            spec check and fake float (Node)
├── firmware/
│   ├── tasks.md              firmware work that the hardware needs
│   ├── rust/                 float firmware for hardcore-sonar 0.5 (ESP32-C3)
│   ├── micropython/          float firmware (XIAO ESP32-C3 and 0.4, JSN-SR04T)
│   └── pga460/               PGA460 UART experiments (MicroPython, Oct 2024)
├── mobile/
│   ├── android/              Android app (Kotlin + Compose)
│   └── ios/                  iPhone app, not started; how to run the fake float
├── cloud/
│   ├── trip-service/         backend (Spring Boot + MongoDB)
│   ├── web/                  web app (Angular + Leaflet)
│   └── tile-service/         offline-map tile cache (stub, issue #52)
└── hardware/
    ├── hardware-spec.md      hardware specification
    ├── tuss4470-prototype-plan.md  plan for the next prototype
    ├── pcb/                  Gerbers (EasyEDA exports)
    │   ├── hardcore-sonar-0.4/  baseline board: EasyEDA source, BOM, Gerbers, render; kicad/ = KiCad 9 copy
    │   └── hardcore-sonar-0.5/  0.4 with JLCPCB Basic parts: KiCad project, routed with TUSS4470 and GPS; jlcpcb/ order files out of date
    └── enclosure/
        ├── freecad/          FreeCAD bodies + STL/G-code
        └── fusion/           Fusion 360 "Deeper" (.f3d, .stl)
```

## Where things live

| What | Where |
|---|---|
| Firmware, apps, cloud, Gerbers, 3D | this repo (see [Repository layout](#repository-layout)) |
| PCB sources (7 projects) | EasyEDA Standard, account `golovkobalak`: `sonar`, `sonar ESP32C#`, `hardcore-sonar`, `hardcore-sonar-0.4`, `PGA-460 prototype` |
| Cloud backend + web | [`cloud/`](cloud/) (copied from [TripService](https://github.com/AlexGolovko/TripService) and the TripServiceFrontend repo, Dec 2026) |
| PGA460 library | [PGA460-ESP32_Library](https://github.com/AlexGolovko/PGA460-ESP32_Library); experiments in `firmware/pga460/` |
| App distribution | Firebase project `ultrasonicdeeper` |
| Code quality | SonarCloud `alexgolovko_Android_DeepMapper` |
| Fusion 360 body | Autodesk hub "deep mapper" → design "Deeper"; backup in `hardware/enclosure/fusion/` |

---

## Open questions & next steps

1. **Get one depth reading in water with the TUSS4470 on 0.5.** The schematic and layout are done (Dec 2026); next are the fit test, the order and new firmware. Plan with steps and checks: [`hardware/tuss4470-prototype-plan.md`](hardware/tuss4470-prototype-plan.md). Requirements: [spec §7](hardware/hardware-spec.md#7-goal-hardware-next-generation-05--tuss4470). Transducer chosen (owner, 25 Dec 2026), not ordered yet: LH-SS200-02A, the ~€25 200 kHz "Cheap Bathymetry" type from the [Open Echo list](https://github.com/Neumi/open_echo#transducers) ([Alibaba listing](https://www.alibaba.com/product-detail/Range-customization-lakes-river-surveys-no_1600829423846.html), size and weight unknown; most likely needs a new case bottom). Next steps: [0.5 task list](hardware/pcb/hardcore-sonar-0.5/tasks.md#sonar-transducer). Open Echo has no licence file, so our circuit is drawn from TI's datasheet and only compared with it.
2. ~~Which PCB was actually built and tested?~~ `hardcore-sonar` 0.4: JLCPCB bare board, hand-assembled, worked in water (owner, Dec 2026). The "christ pcb" is probably this cross-shaped board (хрест = cross) *(guess)*.
3. New firmware for 0.5: the Rust firmware is written, with depth, battery, GPS and power-off, and waits for a test on a board. Tasks are in [`firmware/tasks.md`](firmware/tasks.md). Port firmware to `hardcore-sonar` 0.4. Reading GPS needs 0.5 and its new firmware: 0.4 has no GPS fitted (start from `gps.py`, which accepts only `$GPGGA`).
4. ~~Confirm what the AUIRF7343Q switches.~~ It is the main power switch (schematic, Dec 2026). Other schematic findings: see [hardware spec §8](hardware/hardware-spec.md#8-findings-to-check-before-the-next-board).
5. Field results: photos, measured accuracy vs. a reference depth (also asked in issue #53).
6. Deploy TripService or drop it; point `CLOUD_URL` at a real host.
7. Faster offline maps (issue #52).
8. **Security:** move Wi-Fi credentials out of `firmware/micropython/boot.py` into a git-ignored `secrets.py` and change that password. It is in the public history.
9. **Tech debt, battery safety:** `hardcore-sonar` 0.4 and 0.5 have no low-battery cutoff in hardware. On 0.5 the firmware switches off at 3.2 V *(not tested on a board)*. 0.4 also has no battery temperature check while charging; 0.5 has wire holes for a sensor. Cheap fixes: [hardware spec §8](hardware/hardware-spec.md#tech-debt-battery-safety).
10. **Tech debt, echo noise filter:** `hardcore-sonar` 0.5 has only a small 100 pF capacitor (C49) on the echo line (GPIO3, about 32 mm from the TUSS4470 to the ESP32). The owner will not solder small parts by hand (Dec 2026), so it cannot be changed on a finished board. If the bench test shows noise, first average several readings in firmware. If that is not enough, raise C49 to about 1 nF in the next board version. Not 100 nF: it would blur depth by about 60 cm *(estimate)*.
11. **Tech debt, Wi-Fi password:** the Rust firmware for 0.5 takes one password from `firmware/rust/.env` when it is built, so every float from the same build shares it, and it can be read from the built file. The CI build uses a public test password. Accepted for the prototype (owner, Dec 2026). Before giving floats to other people: make a random password on first start, keep it in the float's memory (NVS), show it over USB only, and put it on the float as a Wi-Fi QR code.
12. **Tech debt, firmware update over Wi-Fi:** the Rust firmware for 0.5 can only be updated over USB. Accepted for the prototype (owner, Dec 2026). **Decide before sealing the first case:** if USB cannot be reached, fixing a bug means opening it. The update needs a flash layout with room for two firmwares (about 1.24 MB each, the flash is 4 MB), and that new layout must itself be flashed over USB once. The float must go back to the old firmware if the new one does not start. Anyone with the Wi-Fi password could update the float, so fix the shared password (item 11) first.
13. **Tech debt, Android app:** the iPhone app comes first, and there is no Android test phone now (owner, Dec 2026). Found by reading the code, not tested on a phone:
    - `404` and `500` from 0.5 are ignored, so an old depth stays on screen. Silence after the first message is not noticed either.
    - It likely crashes from about 27.5 m: the depth colours end at 27 m.
    - Points without phone GPS are saved in central Kyiv, the start value of the location.
    - The float's position and `echo` are not used.
    - Battery volts are shown with `%`.
    - osmdroid is archived, and bulk download of map tiles from openstreetmap.org breaks its tile policy.
    - The reconnect fix is in the code, but not tested on a phone.
    - The connect steps in `MainActivity.kt` still name the old "microsonar" Wi-Fi.

---

## Quick start

**Firmware for `hardcore-sonar` 0.5 (Rust)**

One-time setup: [`firmware/CLAUDE.md`](firmware/CLAUDE.md#rust-firmware-rust-board-05). Then, with the board on USB:

```bash
cd firmware/rust
cargo run --release          # build, flash, show the log
```

**Firmware for the XIAO ESP32-C3 (MicroPython)**

```bash
pip install esptool adafruit-ampy          # or: pipx install esptool adafruit-ampy
# firmware image (gitignored *.bin): download ESP32_GENERIC_C3-20230426-v1.20.0.bin from micropython.org
# hold BOOT, tap RESET, release BOOT
esptool.py --chip esp32c3 --port /dev/cu.usbmodem1401 erase_flash
esptool.py --chip esp32c3 --port /dev/cu.usbmodem1401 --baud 460800 \
  write_flash -z 0x0 ESP32_GENERIC_C3-20230426-v1.20.0.bin
cd firmware/micropython && ./uploader.sh /dev/cu.usbmodem1401
screen /dev/cu.usbmodem1401 115200         # serial console
```

Then join Wi-Fi `sonar` and connect to `ws://192.168.4.1:5000/sonar`.

**Android app** (`mobile/android/`)

1. Add `local.properties` with `sdk.dir`.
2. Secrets: copy `.env.example` to `.env` in the repo root (gitignored), fill it in, and load it with `set -a; source .env; set +a` before building. Releases also need `mobile/android/secret/google_auth_cred.json` (Firebase service-account key, gitignored). CI reads the same names from GitHub Secrets.
3. `./gradlew assembleDebug`, or `./gradlew release` to push to Firebase App Distribution.

---

License: see [LICENSE](LICENSE).
