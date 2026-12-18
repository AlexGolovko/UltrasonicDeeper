# CLAUDE.md — cloud

Fishing-trip sync, localhost only, never deployed. Copied from the original TripService / TripServiceFrontend repos (history stays there). Root `CLAUDE.md` holds repo rules and the float → phone JSON contract.

## Structure

- `trip-service/`: Spring Boot 3.2 (Java), MongoDB, Spring Security + JWT cookie, OpenAPI. Model `User 1:N Trip 1:N SonarData`. Dockerfile targets AWS DocumentDB.
- `web/`: Angular 17, login/signup, trips dashboard, Leaflet map of readings. Dev server proxies API calls to `:8080` (`proxy.conf.json`).
- `tile-service/`: empty stub for an offline-map tile cache.

## Commands

```bash
cd trip-service && ./gradlew bootRun     # needs MongoDB, e.g. docker compose -f docker-compose-mongo.yml up
cd trip-service && ./gradlew test --tests '*TripServiceApplicationTests'
cd web && npm install && npm start       # ng serve with proxy to :8080
cd web && npm test                       # Karma
```

Secret config files for trip-service were not copied; it may not start without recreating them (`application-common.yaml` is the only tracked config).
