# CLAUDE.md — firmware

MicroPython 1.20 on XIAO ESP32-C3. Root `CLAUDE.md` holds repo rules and the float → phone JSON contract.

## Tasks

Firmware work that the hardware needs is in [`tasks.md`](tasks.md). Read it before changing firmware.

When a board change needs firmware work, add it there in the same step, with the reason. Do not put firmware tasks in hardware files or hardware tasks in `tasks.md`: link instead. Tick a task only after testing it on a real board.

## Structure

- `micropython/`: float firmware. `boot.py` creates the Wi-Fi AP; `main.py` → `microdot_async_runner.py` serves the websocket and pushes JSON every 200 ms.
- Pin assignments are centralized in `micropython/pins.py`.
- `microdot*.py` and `ulogging.py` are vendored library files; don't edit them for app logic.
- `runner.py` is dead code. `gps.py` (NMEA parser on UART1) is not wired into `main.py` yet.
- `switcher.py` powers the float off (pulls D0 low) after ~10 min with no client.
- `pga460/`: separate PGA460 UART experiments, not part of the float firmware.

## Commands

From `micropython/`, needs `esptool` + `adafruit-ampy` (full flashing steps in README Quick start):

```bash
./uploader.sh /dev/cu.usbmodem1401      # ampy put every *.py to the board
screen /dev/cu.usbmodem1401 115200      # serial console / REPL
```

No tests; verify on the device. The MicroPython `*.bin` image is gitignored.

## Known gotcha

Wi-Fi credentials are hardcoded in `micropython/boot.py` and are in public history. Plan is to move them to a gitignored `secrets.py`; don't add new secrets to tracked files.
