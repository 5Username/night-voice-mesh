# Architecture

## High-Level Data Flow
1. Node samples audio locally during night mode only.
2. Rust DSP extracts features and runs lightweight classifier entirely on-device.
3. Only events exceeding configurable confidence threshold are turned into compact metadata packets.
4. Packets are handed to the local mesh (Go DTN layer).
5. Mesh stores and opportunistically forwards metadata toward any upstream gateway.
6. Gateway posts metadata to the Vercel API.
7. Dashboard displays events, node health, and mesh status. No audio is ever present.

## Components
- `firmware/` — Rust edge firmware (DSP, classifier, night-mode, radio driver)
- `mesh-relay/` — Go delay-tolerant networking and relay
- `ml/` — Python training, feature definition, model export
- `dashboard/` — TypeScript Next.js operator surface for Vercel
- `hardware/` — Schematics, BOM candidates, enclosure notes (to be populated)

## Non-Goals
- Continuous audio streaming
- Speech-to-text or speaker identification
- Any endpoint that can return waveform or spectrogram of field audio
