# CLAUDE.md — Android app

Kotlin + Jetpack Compose, package `com.gmail.golovkobalak.sonar`, minSdk 30. Root `CLAUDE.md` holds repo rules and the float → phone JSON contract.

## Architecture

- OkHttp websocket (`service/WebsocketService.kt`) with auto-reconnect receives float frames, parsed into `model/SonarData.kt`; phone GPS (`service/LocationHelper.kt`) is merged into each reading.
- Room DB in `config/DatabaseConfig.kt`: `TripEntity` 1:N `SonarDataEntity`. Schemas are exported to `app/schemas/`; a schema change needs a version bump and migration.
- osmdroid map with offline tile download (`MapActivity`, `util/CacheManager*`).
- `DashboardActivity` / `service/TripService.kt`: login and cloud sync, WIP.
- Build-type URLs are `buildConfigField`s in `app/build.gradle.kts`: release `SONAR_URL` = the float, debug `SONAR_URL` = `ws://10.0.2.2:8082/sonar` (emulator host). `CLOUD_URL` is `http://10.0.2.2:8080` in both.

## Commands

From this folder, JDK 21, needs `local.properties` with `sdk.dir`:

```bash
./gradlew assembleDebug
./gradlew build                          # what CI runs first
./gradlew test                           # unit tests (none exist yet)
./gradlew connectedAndroidTest           # instrumented tests, need device/emulator
./gradlew :app:connectedDebugAndroidTest -Pandroid.testInstrumentationRunnerArguments.class=com.gmail.golovkobalak.sonar.ExampleInstrumentedTest
```

## Release / CI

- Release signing uses `release.keystore` and reads `KEY_STORE_PASSWORD`, `ALIAS`, `KEY_PASSWORD` from env: `set -a; source ../../.env; set +a`.
- `./gradlew release` uploads to Firebase App Distribution (needs `secret/google_auth_cred.json`); don't run it unless asked.
- CI (`.github/workflows/UltrasonicSonar.yaml`) runs on every push: build, test, assembleDebugAndroidTest, SonarCloud, then `release`.
