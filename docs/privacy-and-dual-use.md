# Privacy and Dual-Use Checklist

## Hard Technical Constraints
- Raw PCM / audio samples never leave the node.
- No continuous streaming endpoint exists in firmware, mesh, or cloud API.
- Event packets contain only: timestamp, node ID, event class, confidence, optional coarse location, optional non-invertible feature summary.
- "Unusual human-voice" class is defined as acoustic anomaly (energy, duration, basic spectral statistics). It is deliberately non-semantic and non-identifying.
- Operator dashboard has zero audio playback or visualization of field waveforms.

## Procedural Constraints
- Intended use is restricted to authorized community security and research.
- Covert personal surveillance is prohibited.
- Open-hardware and open-source firmware are required so independent audit is possible.
- Model cards and feature definitions must be published.

## Residual Risks
Any acoustic sensor can be misused. Mitigations are technical (no raw audio path), procedural (authorized deployment only), and transparency (open design).

This document is living and must be updated before any field trial.
