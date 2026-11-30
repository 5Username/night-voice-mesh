# Night-Voice Mesh

**Privacy-preserving, ultra-cheap solar-powered distributed acoustic event detection for authorized community security and research.**

## Core Principles
- On-device heavy filtering only
- Detects only: gunshot-class impulse, vehicle, unusual human-voice activity (non-transcriptive)
- High-confidence events leave the local mesh as metadata only
- **No continuous audio streaming. Raw audio never leaves the node.**
- Open hardware + open source by design

## Intended Use
Authorized community security / research / open-hardware acoustic event detection in villages, river valleys, and similar environments. Covert personal surveillance is explicitly out of scope and prohibited by the project charter.

## Architecture Overview
- **Edge (Rust)**: Real-time DSP + on-device classifier + night-mode solar node
- **Mesh (Go)**: Delay-tolerant networking, store-and-forward of metadata packets only
- **ML (Python)**: Offline model training / export for on-device use + Grok integration for operator analysis
- **Operator (TypeScript / Vercel)**: Dashboard and API that accept metadata only. No audio endpoints.

## Privacy & Dual-Use
See [docs/privacy-and-dual-use.md](docs/privacy-and-dual-use.md). This is a first-class requirement, not an afterthought.

## Status
Phase 0 scaffold. No performance claims. No field deployment yet.

## License
See LICENSE. Hardware components intended for CERN-OHL or equivalent open-hardware terms; software under strong copyleft or permissive as decided in Phase 0.
