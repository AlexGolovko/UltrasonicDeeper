# hardcore-sonar 0.4: proposal

## Why

The module-based floats (WEMOS D1 mini, then XIAO ESP32-C3 on a carrier) were bulky and needed USB to charge. The float has to be sealed, small enough to cast, and charge without a connector.

## What

One custom board (EasyEDA, 8 Apr 2024) that does everything the float needs:

- ESP32-C3-WROOM-02U-N4 with an external U.FL antenna, running the MicroPython firmware and the `sonar` Wi-Fi access point.
- JSN-SR04T waterproof ultrasonic sensor on CN2 for depth.
- Qi wireless charging and a Li-ion charger in one chip (BQ51050B), so the case has no openings.
- 3.3 V from a buck-boost converter (TPS63001), so the full 3.0–4.2 V battery range is usable.
- Touch-to-wake through the case wall (TTP233H) with a soft power latch held by GPIO0, so the firmware can switch the float off.
- Cross-shaped 2-layer board that fits a Ø70 mm spherical case.
- A SAM-M10Q GPS footprint in the schematic, never wired.

## Impact

- It is the last board that was built and worked in water (owner, Dec 2026), so it is the **baseline** for every later board.
- The firmware pin map (`firmware/micropython/pins.py`) matches this board.
- It was hand-assembled with 1206 parts. The owner will not hand-assemble again, which led to [0.5](../hardcore-sonar-0.5/proposal.md).

Details: [design.md](design.md). Status: [tasks.md](tasks.md).
