# Night-Voice Mesh

**Privacy-preserving, ultra-cheap solar-powered distributed acoustic event detection for authorized community security and research.**

## Core Principles
- On-device heavy filtering only
- Detects: gunshot-class impulse, vehicle, unusual human-voice activity (non-transcriptive)
- High-confidence events leave the local mesh as **metadata only**
- **No continuous audio streaming. Raw audio never leaves the node.**
- Open hardware + open source by design

## Locked Hardware Baseline
- MCU: **ESP32-C3**
- MEMS mic: **INMP441** (I2S)
- Radio: **SX1262** LoRa

## Current Status (Cycle 4)
- Rust: embassy-style skeleton, I2S mic contract, SX1262 metadata TX serialization
- Go: DTN queue + protocol with unit tests and a small simulation binary
- Dashboard: API-key auth (timing-safe), audio rejection, pluggable store interface
- Hardware: text netlist + symbol/pin intent for the locked platform
- ML: non-semantic feature extraction script (synthetic data only)

## Quick Links
- [Architecture](docs/architecture.md)
- [Privacy & Dual-Use](docs/privacy-and-dual-use.md)
- [BOM / Hardware](docs/bom-candidates.md)
- [Roadmap](docs/roadmap.md)

## License
See LICENSE.
