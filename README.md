# Night-Voice Mesh

Privacy-preserving acoustic event mesh for **authorized** community security and research.

**Hard rules**
- On-device filtering only
- Metadata leaves the mesh; raw audio does not
- No continuous streaming
- Open design for audit

## Current status (Cycle 9)

**Software — functional locally**
- Dashboard + Leaflet map + API + auth + rate limit + audit
- Go DTN + gateway
- Python event injector
- End-to-end demo path documented

**Hardware & pilot — engineering packages complete, physical work remaining**
- ESP32-C3 / INMP441 bring-up guide
- SX1262 driver structure + configurable duty-cycle guard
- KiCad drawing checklist + sheet specs + netlist
- Authorized data collection protocol
- External privacy review package (ready to hand to a reviewer)
- Enclosure & solar prototype notes

See [docs/pilot-readiness.md](docs/pilot-readiness.md) and [docs/local-functional.md](docs/local-functional.md).

## Quick local demo
```bash
cd dashboard && npm install
NVM_API_KEY=devkey npm run dev
# other terminal
python3 scripts/e2e_inject.py -n 6
```

## License
See LICENSE.
