# CLAUDE.md — firmware

Two firmwares: Rust in `rust/` for `hardcore-sonar` 0.5, MicroPython 1.20 in `micropython/` for 0.4 and the XIAO float. Root `CLAUDE.md` holds repo rules and the float → phone JSON contract.

## Tasks

Firmware work that the hardware needs is in [`tasks.md`](tasks.md). Read it before changing firmware.

When a board change needs firmware work, add it there in the same step, with the reason. Do not put firmware tasks in hardware files or hardware tasks in `tasks.md`: link instead. Tick a task only after testing it on a real board.

## Rust firmware (`rust/`, board 0.5)

ESP32-C3 only, on ESP-IDF v5.5.5. All versions are pinned. Do not run a plain `cargo update`: newer `libc` and `rustix` do not build with the pinned nightly Rust.

One module, one job. Logic without ESP32 libraries goes to `src/lib.rs` and is tested on the Mac; hardware modules stay thin and belong to `src/main.rs`.

- Logic: `reading.rs` (the JSON message), `echo.rs` (depth from samples, echo as Base64), `tuss.rs` (SPI frames of the TUSS4470), `nmea.rs` (GPS lines), `power.rs` (when to switch off), `ds18b20.rs`, `log_buffer.rs`.
- Hardware: `sonar.rs` (burst and listening), `battery.rs`, `gps.rs`, `temperature.rs`, `server.rs` (Wi-Fi and websockets), `logs.rs`, `pins.rs` (all pins).
- `src/main.rs`: start order and the 200 ms loop. GPIO0 (power hold) must stay the first thing it sets.
- The sonar and the battery share ADC1: use them one after the other, never from two threads.
- `src/sampling.rs`: sampling test, only built with `--features sampling-test`.

Setup, once:

```bash
brew install rustup espflash websocat
export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"   # needed in every shell
cargo install ldproxy --version 0.3.5
cp rust/.env.example rust/.env                                       # then set your own Wi-Fi password
```

The password ends up inside the built firmware: never commit or share built files.

CI (`.github/workflows/firmware.yaml`) tests and builds every push that changes `rust/`. Its artifact `sonar-firmware-<commit>` has the public test password `sonar-ci-test`, so use it for tests only. Unzip and flash it (this also erases the saved settings):

```bash
espflash write-bin --chip esp32c3 0x0 sonar-firmware.bin
```

From `rust/`:

```bash
cargo test --lib --target aarch64-apple-darwin   # tests on the Mac
cargo build --release                            # the first build downloads ESP-IDF (about 5 GB)
cargo run --release                              # build, flash over USB, show the log
espflash monitor | tee float.log                 # log over USB, including crash reports
websocat ws://192.168.4.1:5000/logs | tee float.log   # log over Wi-Fi "sonar"
websocat -bU ws://192.168.4.1:5000/raw > pings.raw    # all samples, until Ctrl+C
```

The log shows the commit of the build at the start and when a `/logs` client joins: `sonar firmware 0.1.0 (a7a110c)`. `+changes` after it means that `rust/` had uncommitted changes.

Never log the Wi-Fi password. `logs.rs` hides the debug lines of `esp_idf_svc::wifi`, because they print it.

`pings.raw` holds 11,232 bytes per ping. With numpy: `np.fromfile("pings.raw", "<u2")`, cut it to whole pings, then `.reshape(-1, 5616)`. Use it to tune `MIN_ABOVE_NOISE` and `BLIND` in `echo.rs`.

After changing `reading.rs` or `docs/sonar-api.yaml`, check that they still match. CI does the same (`.github/workflows/sonar-api.yaml`). From `docs/api-check/`:

```bash
npm ci && npm run check
```

Sampling test (does the ADC keep up while Wi-Fi runs?): flash with `cargo run --release --features sampling-test`, join Wi-Fi `sonar`, then run `python3 check_samples.py` (10 minutes). Flash the normal build again afterwards.

## Structure (MicroPython)

- `micropython/`: float firmware. `boot.py` creates the Wi-Fi AP; `main.py` → `microdot_async_runner.py` serves the websocket and pushes JSON every 200 ms.
- Pin assignments are centralized in `micropython/pins.py`.
- `microdot*.py` and `ulogging.py` are vendored library files; don't edit them for app logic.
- `runner.py` is dead code. `gps.py` (NMEA parser on UART1) is not wired into `main.py` yet.
- `switcher.py` powers the float off (pulls D0 low) after ~10 min with no client.
- `pga460/`: separate PGA460 UART experiments, not part of the float firmware.

## Commands (MicroPython)

From `micropython/`, needs `esptool` + `adafruit-ampy` (full flashing steps in README Quick start):

```bash
./uploader.sh /dev/cu.usbmodem1401      # ampy put every *.py to the board
screen /dev/cu.usbmodem1401 115200      # serial console / REPL
```

No tests for the MicroPython code; verify on the device. The MicroPython `*.bin` image is gitignored.

## Known gotcha

Wi-Fi credentials are hardcoded in `micropython/boot.py` and are in public history. Plan is to move them to a gitignored `secrets.py`; don't add new secrets to tracked files.
