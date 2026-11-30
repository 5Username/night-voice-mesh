// Real-time audio DSP modules.
// Features are deliberately chosen to be non-invertible to speech content.

pub mod impulse;
pub mod energy;
pub mod spectral;

// Placeholder feature vector that will be fed to the on-device classifier.
#[derive(Clone, Copy, Debug)]
pub struct FeatureVector {
    pub impulse_score: f32,
    pub energy_ratio: f32,
    pub spectral_centroid: f32,
    pub modulation_depth: f32,
    // Additional non-semantic features only
}
