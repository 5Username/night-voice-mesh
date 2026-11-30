// On-device classifier.
// Input: FeatureVector (non-semantic)
// Output: class + confidence
// Only high-confidence results may leave the node.

use crate::dsp::FeatureVector;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EventClass {
    GunshotLike,
    Vehicle,
    UnusualVoiceActivity,
    None,
}

#[derive(Clone, Copy, Debug)]
pub struct Classification {
    pub class: EventClass,
    pub confidence: f32,
}

pub fn threshold_for(class: EventClass) -> f32 {
    // Configurable per-class thresholds. Defaults are conservative placeholders.
    match class {
        EventClass::GunshotLike => 0.75,
        EventClass::Vehicle => 0.70,
        EventClass::UnusualVoiceActivity => 0.80, // highest bar for privacy-sensitive class
        EventClass::None => 1.0,
    }
}

pub fn classify(features: &FeatureVector) -> Classification {
    // Scaffold logic — replace with exported TinyML / threshold model
    // from the Python training pipeline once authorized data exists.
    if features.impulse_score > 0.6 {
        return Classification {
            class: EventClass::GunshotLike,
            confidence: features.impulse_score,
        };
    }
    if features.modulation_depth > 0.4 && features.energy_ratio > 0.3 {
        return Classification {
            class: EventClass::Vehicle,
            confidence: 0.65,
        };
    }
    // Unusual voice activity left to higher-level model; default to None
    Classification {
        class: EventClass::None,
        confidence: 0.0,
    }
}
