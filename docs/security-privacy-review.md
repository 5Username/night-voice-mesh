# Security & Privacy Review — Cycle 5

**Scope:** Current repository state (firmware scaffold, mesh DTN, operator API, hardware netlist).
**Date:** 2026-11-30
**Status:** Living document. Not a formal third-party audit.

## Privacy Controls (Technical)

| Control | Status | Notes |
|---------|--------|-------|
| Raw audio never leaves node | Enforced by design | Analysis window is short and zeroed after use |
| No continuous streaming endpoint | Present | None exists in firmware, mesh, or API |
| Metadata-only packets | Present | Class, confidence, short non-invertible features |
| Voice-activity class non-semantic | Present | Highest confidence threshold; no ASR / speaker ID |
| API rejects audio-like fields | Present | Explicit 400 on audio/pcm/waveform/samples/spectrogram |
| Night-mode gating | Scaffold | Reduces sampling outside intended hours |
| Operator dashboard has no media player | Present | Map + table of metadata only |

## Authentication & API Hardening

| Control | Status | Notes |
|---------|--------|-------|
| API key required | Present | Fail-closed unless NVM_ALLOW_INSECURE=1 |
| Timing-safe compare | Present | crypto.timingSafeEqual |
| Bearer + X-Api-Key | Present | |
| Optional IP hashing | Present | One-way, salted |
| Durable store interface | Present | Vercel KV preferred |

## Dual-Use & Procedural

- Intended use restricted to authorized community security / research / open hardware.
- Covert personal surveillance is out of scope and prohibited by project charter.
- Open repository enables independent review.
- Residual risk of any acoustic sensor remains; mitigations are technical + procedural + transparency.

## Open Items / Recommendations

1. Replace in-memory fallback with mandatory durable store for any non-dev deployment.
2. Add rate limiting and request-size limits on the API.
3. Complete formal third-party privacy review before field trials.
4. Publish model cards and feature definitions once a real classifier exists.
5. Document physical security of nodes (tamper evidence, placement policy).
6. Ensure LoRa airtime and duty-cycle comply with local radio regulations.

## Conclusion of this pass

The architecture continues to meet the original privacy-by-design mandate. No continuous audio path or semantic speech processing has been introduced. Further hardening and external review are required before any operational deployment.
