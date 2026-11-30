// Real-time audio DSP — non-semantic features only.

pub mod impulse;
pub mod energy;
pub mod spectral;

#[derive(Clone, Copy, Debug, Default)]
pub struct FeatureVector {
    pub impulse_score: f32,
    pub energy_ratio: f32,
    pub spectral_centroid: f32,
    pub modulation_depth: f32,
    pub duration_ms: f32,
    pub zero_crossing_rate: f32,
}

/// Extract features from a short local window of samples.
/// Window is discarded after feature extraction.
pub fn extract_features(samples: &[i16]) -> FeatureVector {
    FeatureVector {
        impulse_score: impulse::detect_impulse(samples),
        energy_ratio: energy::short_to_long_ratio(samples),
        spectral_centroid: spectral::centroid(samples),
        modulation_depth: energy::modulation_depth(samples),
        duration_ms: 0.0, // filled by higher-level tracker
        zero_crossing_rate: energy::zcr(samples),
    }
}
