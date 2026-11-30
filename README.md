# Night-Voice Mesh

Privacy-preserving solar-powered acoustic event mesh for authorized community security and research.

**No continuous audio. Metadata only. Open by design.**

## Hardware baseline
ESP32-C3 · INMP441 · SX1262 LoRa

## Cycle 5 status
- Rust: embassy-executor + esp-hal dependencies, blink task, I2S/analysis task structure
- Dashboard: @vercel/kv support, simple map surface, hardened auth
- Hardware: KiCad project stub + footprint assignment table
- DTN: custody ACK, multi-hop scoring, unit tests
- Security/privacy review document published

## Docs
- [Architecture](docs/architecture.md)
- [Privacy & Dual-Use](docs/privacy-and-dual-use.md)
- [Security & Privacy Review](docs/security-privacy-review.md)
- [Roadmap](docs/roadmap.md)

## License
See LICENSE.
