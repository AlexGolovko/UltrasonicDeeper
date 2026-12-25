# Firmware tasks

Firmware work that the hardware needs. Hardware tasks stay with the board; anything the firmware must do because of a board change goes here.

- One checkbox per task, with the reason. Tick it only after it was tested on a real board.
- *(assumption)* = calculated or simulated, not measured yet.

## `hardcore-sonar` 0.5

Board details: [design.md](../hardware/pcb/hardcore-sonar-0.5/design.md). **Do not flash the current MicroPython firmware on 0.5:** it drives GPIO6 and GPIO7 as LEDs, and they now belong to the sonar chip.

| GPIO | Job on 0.5 |
|---|---|
| 0 | Power hold: high = float stays on |
| 1 | Battery voltage, halved |
| 2 | TUSS4470 IO2: the 200 kHz burst |
| 3 | TUSS4470 VOUT: the echo |
| 4 | DS18B20 temperature |
| 5, 6, 7, 8 | TUSS4470 SPI: SDO (chip to ESP32), SCLK, SDI (ESP32 to chip), NCS |
| 10 | Red LED, the only one the firmware controls |
| 20, 21 | GPS serial: RX, TX |

### Base

- [ ] Start the new firmware in Rust (`esp-idf-svc`). Why: MicroPython 1.20 has no fast (DMA) ADC, which the echo needs.
- [ ] Use the pins above. Show status with one LED instead of three.
- [ ] Keep the Wi-Fi AP, the websocket and the JSON message unchanged for the first depth reading, so the app works as it is.
- [ ] Keep Wi-Fi credentials in a gitignored file, never in tracked code.

### Power

**The base Rust firmware (`rust/`) never switches the float off and has no low-battery cutoff.** Use it on the bench only, until the tasks below are done.

- [ ] Set GPIO0 high as the first thing at boot. Why: the float stays on only while the touch pad is held, until GPIO0 is high.
- [ ] Measure the time from reset to GPIO0 high. It must be well under 1 s, because C48 keeps the power on for only about 1 s after a reset *(assumption)*.
- [ ] Switch off by setting GPIO0 low and then waiting, without a reset. Because of C48, power drops after about 1–4 s *(assumption)*, so wait 5 s. Today's code resets after 100 ms, which would turn the float back on.
- [ ] Switch off after about 10 minutes without a client, as today. Why: the touch pad can only switch the float on.
- [ ] Switch off when the battery is at about 3.2 V *(assumption)*, after several low readings in a row. Why: nothing on the board stops deep discharge, only the battery's own protection.

### Battery

- [ ] Read GPIO1 with the factory-calibrated ADC and multiply by 2, without the old 0.9237 factor.
- [ ] Wait at least 60 ms after power-on before the first reading. Why: C29 needs about 51 ms to settle *(assumption)*.
- [ ] On USB the reading is the USB voltage (about 5 V), not the battery. Do not treat it as a battery level.

### Sonar (TUSS4470)

- [ ] Talk to the chip over SPI at 500 kHz or less (chip limit).
- [ ] Use IO_MODE 0 or 3 only. Why: IO1 is wired to 3.3 V, so modes 1 and 2 cannot work.
- [ ] Set the transmit strength (register 0x16) to 0x0E: 19 V, 10 mA charging, and the "off" bit (VDRV_HI_Z) cleared, which is set at power-on. Do not use 0xF until the bench test shows it works.
- [ ] Set the chip's filter for 200 kHz and send the burst on GPIO2.
- [ ] Wait until the burst capacitors are charged before the next ping. Charging normally takes under 4 ms *(assumption)*.
- [ ] Sample GPIO3 with the DMA ADC, with a sampling window of at least 1 µs. Why: the resistors on this line are too slow for a shorter one *(assumption)*.
- [ ] Turn the echo into depth, and send `status` `300` when there is no echo. Strong echoes are cut flat at the top: that is normal.
- [ ] If the echo is noisy, average several pings first. Why: there is only a small noise filter on this line (C49, 100 pF).
- [ ] If the 22 V supply drops when the battery is nearly empty, use a lower transmit strength or switch off earlier.

### GPS

A separate change, after the first depth reading.

- [ ] Read NMEA text on GPIO20/21 at 115200 baud. `gps.py` is a starting point, but it accepts only `$GPGGA`; check which prefixes the module sends (for example `$GNGGA`).
- [ ] Send the position to the phone. This changes the JSON message: firmware, Android and cloud together.

## Current MicroPython firmware (XIAO floats)

- [ ] Move the Wi-Fi credentials from `micropython/boot.py` to a gitignored `secrets.py` and change the password. Why: it is in the public history.
