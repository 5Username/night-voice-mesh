# Night-Voice Mesh

**Privacy-preserving, ultra-cheap solar-powered distributed acoustic event detection for authorized community security and research.**

## Core Principles
- On-device heavy filtering only
- Detects: gunshot-class impulse, vehicle, unusual human-voice activity (non-transcriptive)
- High-confidence events leave the local mesh as **metadata only**
- **No continuous audio streaming. Raw audio never leaves the node.**
- Open hardware + open source by design

## Locked Hardware Baseline (firmware target)
- MCU: **ESP32-C3**
- MEMS mic: **INMP441** (I2S)
- Radio: **SX1262** LoRa

## Repository Layout
- `firmware/` — Rust `no_std` edge firmware (DSP, classifier, night gate, radio client)
- `mesh-relay/` — Go DTN store-and-forward + simple peer protocol
- `ml/` — Python feature extraction + future training/export
- `dashboard/` — TypeScript Next.js operator surface (Vercel)
- `hardware/` — Schematic & enclosure notes
- `docs/` — Architecture, privacy/dual-use, roadmap, BOM

## Status
Cycle 3 scaffold with concrete hardware target and expanded implementations across all layers. Still pre-measurement; no performance claims.

## Privacy & Dual-Use
See [docs/privacy-and-dual-use.md](docs/privacy-and-dual-use.md).

## License
See LICENSE. Final terms to support both open-source software and open-hardware goals.
