# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Area-specific guidance lives next to the code: `firmware/CLAUDE.md`, `mobile/android/CLAUDE.md`, `cloud/CLAUDE.md`.

## Rule: no untracked files

Every file in this repo is either **tracked** or **gitignored**. `git status` must never show `??`.

- When you create a file, `git add` it in the same step, or add a pattern to `.gitignore` if it must not be committed (build output, IDE files, OS junk, secrets, local config).
- Before finishing any task, run `git status --porcelain | grep '^??'`. It must print nothing. If it prints something, either track it or ignore it, and say which you chose.
- Secrets (Wi-Fi passwords, API keys, keystore passwords, `env.prop`, `secrets.py`, `.env`) are always gitignored, never tracked.
- Never delete an untracked file to satisfy this rule without asking. Ignore it or ask.

## Project orientation

- `README.md` is the single knowledge base (hardware, firmware, app, cloud, decisions, open questions). Read it first, and update it when something changes.
- Layout: `firmware/` (MicroPython on XIAO ESP32-C3; `pga460/` experiments), `mobile/` (Android; iOS not started), `cloud/` (trip-service, web, tile-service stub), `hardware/` (`hardware-spec.md`, pcb Gerbers + `hardcore-sonar-0.4` EasyEDA export, enclosure CAD).
- Work locally. Don't push, open PRs or change external accounts (EasyEDA, Firebase, Autodesk, SonarCloud) unless asked. Every push to any branch triggers CI (`.github/workflows/UltrasonicSonar.yaml`), which distributes a signed APK to Firebase.

## Design philosophy

- Keep it simple. Pick the plainest solution that works.
- Keep it modular: small modules with one job each and clear edges between them. Split by job, not by size.
- Less code is better. Prefer deleting or reusing code over adding it; no speculative abstractions.

## Rule: cost-efficient components

Boards are assembled by JLCPCB. Each **Extended** part type adds about $3 per order (not per board), often more than the part itself. **Basic** and **Preferred Extended** parts have no fee.

- Order of choice: a part already on the board, then Basic or Preferred, then Extended.
- A nearby value or another package is fine if the circuit still works. Check the datasheet, not only the title.
- Use Extended only when no free part does the job. Write the reason and the new fee total in the board's `design.md`.
- Compare total order cost: part price × boards + fees. Check type, price and stock on JLCPCB at the time, not from memory.
- Never trade away safety (battery, charging) or JLCPCB assembly to save a fee. Ask the owner before dropping a feature or battery life.

## Architecture (big picture)

The float is a dumb sensor that only pushes. The phone does GPS, storage, maps and UI. The cloud (trip sync) is WIP and runs on localhost only.

Float → phone contract: Wi-Fi AP `sonar`, websocket `ws://192.168.4.1:5000/sonar`, one JSON text frame every ~200 ms:

```json
{"status": "200", "depth": "3.42", "battery": "3.95", "temperature": "14.5"}
```

All values are strings. `temperature` `-273` = sensor missing.

| `status` | 0.4 (MicroPython) | 0.5 (Rust) |
|---|---|---|
| `200` | valid depth | valid depth |
| `300` | no echo or out of range | not used |
| `404` | not used | sonar works, no echo (`depth` `-1`) |
| `500` | not used | sonar is broken (`depth` `-1`) |

0.5 also sends `latitude` and `longitude` (left out without a GPS fix) and `echo` (Base64, left out with `500`). The app does not use the new codes and fields yet.

This contract is shared by three places: firmware (`firmware/micropython/microdot_async_runner.py`, `firmware/rust/src/reading.rs`), Android (`model/SonarData.kt`, `service/WebsocketService.kt`) and cloud (`SonarData` / `SonarDataDto` in trip-service). Change all of them together.
