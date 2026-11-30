# Night-Voice Mesh

Privacy-preserving solar-powered acoustic event mesh for authorized community security and research.

**No continuous audio. Metadata only. Open by design.**

## Hardware
ESP32-C3 · INMP441 · SX1262

## Cycle 6 status
- Full Leaflet map (OpenStreetMap) + event table
- SX1262 driver structure with airtime estimate + duty-cycle guard hooks
- Expanded KiCad schematic sheets plan + PCB outline
- API: rate limiting, body size limit, structured audit logging
- Security/privacy review updated

## Quick start (dashboard)
```bash
cd dashboard
npm install
NVM_API_KEY=devkey npm run dev
```

## Docs
- [Architecture](docs/architecture.md)
- [Privacy & Dual-Use](docs/privacy-and-dual-use.md)
- [Security & Privacy Review](docs/security-privacy-review.md)

## License
See LICENSE.
