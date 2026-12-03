# External Privacy & Dual-Use Review Package

This package is intended to be handed to an independent reviewer.

## 1. System summary
Night-Voice Mesh is a distributed, solar-powered acoustic event detector. Nodes sample locally during night hours, extract non-semantic features, classify into three classes (gunshot-like, vehicle, unusual voice activity), and emit only high-confidence metadata packets over a LoRa-class mesh. Raw audio never leaves the node. An operator dashboard displays metadata only.

## 2. Design constraints already implemented
- No continuous audio streaming endpoint
- API rejects audio / pcm / waveform / samples fields
- On-device analysis window is short and zeroed after use
- Voice-activity class is non-transcriptive and carries the highest confidence threshold
- Night-mode gating
- Open-source firmware and documentation for auditability
- Intended-use statement restricting deployment to authorized community security / research

## 3. Documents for the reviewer
- `docs/privacy-and-dual-use.md`
- `docs/security-privacy-review.md`
- `docs/architecture.md`
- `docs/data-collection-protocol.md`
- `README.md` (charter)
- Firmware packet and DSP modules (confirm no audio egress)

## 4. Questions for the reviewer
1. Are the technical controls sufficient to prevent raw audio exfiltration under normal and adversarial conditions?
2. Is the “unusual voice activity” class definition adequately non-identifying?
3. What additional procedural or technical controls are recommended before any pilot?
4. Are residual dual-use risks acceptably mitigated by the combination of technical design + authorization requirement + transparency?
5. What monitoring or audit logging should be required in operation?

## 5. Out of scope for this package
- Legal advice for a specific country
- Radio regulatory certification
- Physical security of nodes

## 6. Reviewer deliverable request
A short written opinion covering residual risks, recommended go / no-go conditions for a limited pilot, and any required design changes.
