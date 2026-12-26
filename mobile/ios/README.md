# iOS app

Goal: iOS version of the sonar app (depth, echo, fish and bottom views, offline maps, trip sync).
First step: live depth only (OpenSpec change `ios-live-depth`). The app is not started yet; the fake float below works.

## Fake float

Stands in for the real float, so the app can be tested without hardware. It takes the path, the port and the messages
from [`docs/sonar-api.yaml`](../../docs/sonar-api.yaml), and checks every 0.5 message against it before sending.

Install once, from the repository root (needs Node):

```bash
npm ci --prefix docs/api-check
```

Start it:

```bash
node docs/api-check/fake-float.js depth 5001
```

Port 5001, because on a Mac port 5000 is usually taken by AirPlay Receiver. To change the mode, type its name and press Enter:

| Mode | What it plays |
|---|---|
| `depth` | 0.5 float, depth goes between 2 and 5 m |
| `no-echo` | 0.5 float, `404` |
| `broken` | 0.5 float, `500` |
| `silence` | connected, but sends nothing |
| `0.4` | 0.4 float, only the four old fields |
| `0.4-no-echo` | 0.4 float, `300` |

Address for the simulator: `localhost:5001`. For an iPhone on the same Wi-Fi: port 5001 at the address this prints:

```bash
ipconfig getifaddr en0
```
