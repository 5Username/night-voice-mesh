// On-device classifier.
// Input: FeatureVector
// Output: (EventClass, confidence)
// Only high-confidence results are allowed to become mesh packets.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EventClass {
    GunshotLike,
    Vehicle,
    UnusualVoiceActivity,
    None,
}

pub struct Classification {
    pub class: EventClass,
    pub confidence: f32,
}

pub fn classify(_features: &crate::dsp::FeatureVector) -> Classification {
    // Scaffold. Real model (hand-crafted thresholds or tiny neural net)
    // will be exported from the Python training pipeline.
    Classification {
        class: EventClass::None,
        confidence: 0.0,
    }
}
