# CLAUDE.md

## Rule: no untracked files

Every file in this repo is either **tracked** or **gitignored**. `git status` must never show `??`.

- When you create a file, `git add` it in the same step, or add a pattern to `.gitignore` if it must not be committed (build output, IDE files, OS junk, secrets, local config).
- Before finishing any task, run `git status --porcelain | grep '^??'`. It must print nothing. If it prints something, either track it or ignore it, and say which you chose.
- Secrets (Wi-Fi passwords, API keys, keystore passwords, `env.prop`, `secrets.py`) are always gitignored, never tracked.
- Never delete an untracked file to satisfy this rule without asking. Ignore it or ask.

## Project orientation

- `README.md` is the single knowledge base. Read it first, and update it when something changes.
- Layout: `firmware/` (MicroPython on XIAO ESP32-C3, PGA460 experiments), `mobile/` (Android, iOS), `cloud/` (trip-service, web, tile-service), `hardware/` (pcb, enclosure).
- Work locally. Don't push, open PRs or change external accounts (EasyEDA, Firebase, Autodesk) unless asked.
