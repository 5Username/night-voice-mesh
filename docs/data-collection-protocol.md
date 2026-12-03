# Authorized Acoustic Data Collection Protocol

**This document does not authorize collection.** It describes the minimum process that must be followed before any real training data is gathered or used.

## Principles
- Collection only under explicit authorization from the relevant authority / community leadership.
- Purpose limited to the three event classes: gunshot-like impulse, vehicle, unusual human-voice activity (non-semantic).
- Prefer synthetic + publicly released research datasets first.
- On-device features only; raw audio retained solely for authorized offline training and then deleted or access-controlled.
- No speaker identification, no speech-to-text, no continuous archival of voice.

## Required before any recording
1. Written authorization scope (who, where, when, what classes, retention period).
2. Privacy impact note referencing the project dual-use document.
3. Technical measures: devices record only short clips around triggered events, or are used in controlled test ranges.
4. Consent / notification plan appropriate to the jurisdiction and setting.

## Recommended dataset structure (once authorized)
```
data/
  gunshot_like/
  vehicle/
  unusual_voice_activity/
  negative / ambient/
  METADATA.csv   # file, class, duration, location (coarse), authorization_ref, date
```

## Feature extraction
Use the existing non-semantic pipeline (`ml/train/feature_extraction_notebook.py` and firmware `FeatureVector`). Do not add MFCCs aimed at speech content, speaker embeddings, or ASR lattices.

## Retention
- Raw audio: minimum necessary, encrypted at rest, access-logged, deleted after model export or per authorization terms.
- Exported on-device model + feature definitions: retained and published as model cards.

## Prohibited
- Covert collection
- Continuous always-on voice archival
- Sharing raw audio outside the authorized research team
