# Security & Privacy Review — Updated Cycle 6

## New controls added this cycle
- Fixed-window rate limiting on API (per key / IP hash)
- Hard request body size limit (metadata-scale only)
- Structured audit log (status, action, truncated key hash, IP hash)
- Leaflet map is client-side and displays only metadata already stored
- Dashboard page carries explicit production-protection warning

## Prior controls (still in force)
- No raw audio path
- API rejects audio-like fields
- Timing-safe API key verification, fail-closed
- Night-mode sampling gate
- Non-semantic feature vectors
- Open design for external audit

## Remaining recommendations
1. Move rate limiter and audit log to durable store (Upstash / KV).
2. Add Next.js middleware or proper session auth for the dashboard UI itself.
3. Complete third-party privacy review before field pilots.
4. Measure and enforce real regional LoRa duty-cycle limits in firmware.
5. Physical node hardening and placement policy documentation.
