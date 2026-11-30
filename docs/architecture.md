# Architecture

## Data Flow
1. Night-mode gate (light sensor / schedule).
2. Short I2S windows from INMP441 → on-device DSP + classifier (Rust / ESP32-C3).
3. High-confidence metadata packets only → SX1262.
4. DTN mesh (Go): store-and-forward, custody ACK, multi-hop scoring.
5. Gateway → authenticated API (Vercel).
6. Dashboard: map + event table (metadata only).

## Hardware Target
- ESP32-C3 + INMP441 + SX1262 + solar/LiFePO4 + light sensor

## Key Advanced Features
- Embassy async tasks (blink proof + analysis loop)
- Compact binary LoRa frame
- Custody transfer + ACK
- Score-based forward preference (confidence, hops, TTL)
- Vercel KV-backed event store
- Timing-safe API authentication
- Formal privacy/security checklist
