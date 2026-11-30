\"\"\"
Minimal feature-extraction notebook / script for Night-Voice Mesh.

IMPORTANT:
- Requires authorized acoustic datasets only.
- Features must remain non-semantic and non-identifying.
- This script does not contain or load any real field audio.
- Replace the synthetic generator with authorized loaders when available.
\"\"\"

import numpy as np

def synthetic_window(sr: int = 16000, duration_s: float = 0.5, kind: str = "noise"):
    "\"\"Generate a synthetic window for pipeline testing only.\"\"\"
    n = int(sr * duration_s)
    t = np.arange(n) / sr
    if kind == "impulse":
        x = np.zeros(n)
        x[n // 4] = 0.9
        x += 0.01 * np.random.randn(n)
    elif kind == "vehicle":
        x = 0.3 * np.sin(2 * np.pi * 80 * t) * (1 + 0.4 * np.sin(2 * np.pi * 5 * t))
        x += 0.05 * np.random.randn(n)
    else:
        x = 0.05 * np.random.randn(n)
    return x.astype(np.float32)

def extract_features(x: np.ndarray, sr: int = 16000) -> dict:
    "\"\"Non-semantic features matching the firmware FeatureVector spirit.\"\"\"
    x = x.astype(np.float32)
    energy = np.mean(x ** 2) + 1e-12
    # Simple onset / impulse proxy
    diff = np.diff(np.abs(x), prepend=0)
    impulse_score = float(np.max(diff) / (np.sqrt(energy) + 1e-6))
    impulse_score = min(impulse_score / 10.0, 1.0)

    # Zero-crossing rate
    zcr = float(np.mean(np.abs(np.diff(np.sign(x)))) / 2)

    # Very rough spectral centroid via FFT magnitude
    spec = np.abs(np.fft.rfft(x * np.hanning(len(x))))
    freqs = np.fft.rfftfreq(len(x), 1.0 / sr)
    centroid = float(np.sum(freqs * spec) / (np.sum(spec) + 1e-12))

    # Modulation depth proxy (envelope variation)
    env = np.abs(x)
    mod_depth = float(np.std(env) / (np.mean(env) + 1e-6))

    return {
        "impulse_score": impulse_score,
        "energy": float(energy),
        "zcr": zcr,
        "spectral_centroid": centroid,
        "modulation_depth": mod_depth,
    }

def main():
    print("Night-Voice Mesh — feature extraction scaffold")
    print("Using synthetic windows only. Authorized data required for real training.\n")
    for kind in ["noise", "impulse", "vehicle"]:
        x = synthetic_window(kind=kind)
        feats = extract_features(x)
        print(f"{kind:10s} -> {feats}")

if __name__ == "__main__":
    main()
