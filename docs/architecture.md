# Architecture

## High-Level Data Flow
1. Node samples audio locally during night mode only (light sensor or schedule).
2. Rust DSP extracts non-semantic features and runs lightweight classifier entirely on-device.
3. Only events exceeding configurable confidence threshold become compact metadata packets.
4. Packets enter the local DTN mesh (Go layer on gateway/relay nodes; firmware has thin radio client).
5. Mesh stores and opportunistically forwards metadata toward any upstream gateway.
6. Gateway posts signed metadata to the Vercel API (API-key authenticated).
7. Dashboard shows events, node health, mesh status. **No audio path exists.**

## Locked Hardware Target (firmware)
- MCU: ESP32-C3
- Mic: INMP441 (I2S)
- Radio: SX1262 LoRa

## Advanced Features (scaffolded)
- Confidence-gated emission with per-class thresholds
- Local event log (circular, metadata only) for later dump if authorized
- Duplicate suppression via packet ID + short bloom or LRU
- Night-mode hard gate (no sampling in daylight by default)
- Feature vector deliberately non-invertible (energy, onset, basic spectral stats, modulation depth)
- Operator API supports API-key auth + simple persistence
- DTN: store-and-forward queue with TTL and custody transfer style hand-off

## Non-Goals
- Continuous audio streaming or any raw PCM egress
- Speech-to-text, speaker ID, or semantic content extraction
- Any dashboard or API endpoint that can return waveforms or spectrograms of field audio
