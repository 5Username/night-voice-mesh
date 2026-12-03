# Night-Voice Mesh

Privacy-preserving, solar-powered distributed acoustic event detection for **authorized community security and research**.

**Core rules**
- On-device filtering only
- High-confidence metadata leaves the local mesh
- **No continuous audio streaming — raw audio never leaves the node**
- Open hardware + open source by design

## Hardware baseline
ESP32-C3 · INMP441 (I2S) · SX1262 LoRa · solar + LiFePO4

## Local software is now functional

You can run the full **software** loop today:

```bash
# Dashboard
cd dashboard && npm install
NVM_API_KEY=devkey npm run dev

# Inject synthetic metadata events (another terminal)
python3 scripts/e2e_inject.py -n 8

# Or run the Go mesh → API gateway simulation
cd mesh-relay && go run ./cmd/gateway
```

Open http://localhost:3000 — map and event table update with metadata only.

See [docs/local-functional.md](docs/local-functional.md) and [docs/e2e-test-plan.md](docs/e2e-test-plan.md).

## Repository layout
- `firmware/` — Rust embassy / ESP32-C3 skeleton (DSP, classifier, duty-cycle guard, SX1262 stubs)
- `mesh-relay/` — Go DTN queue, custody, scoring, simulation + gateway
- `dashboard/` — Next.js operator UI (Leaflet map, auth, rate limit, audit)
- `ml/` — Non-semantic feature extraction scaffold
- `hardware/` — Netlist, footprint table, five schematic sheet specs, PCB outline
- `scripts/` — E2E injector and local run helper
- `docs/` — Architecture, privacy, security review, test plan

## Privacy & dual-use
See [docs/privacy-and-dual-use.md](docs/privacy-and-dual-use.md) and [docs/security-privacy-review.md](docs/security-privacy-review.md).

Intended use is restricted to authorized community security and research. Covert personal surveillance is out of scope.

## License
See LICENSE.
