// Metadata-only event packet.
// Deliberately contains no audio samples or invertible spectrogram.

use crate::classifier::{Classification, EventClass};
use crate::dsp::FeatureVector;
use heapless::Vec;

#[derive(Clone, Debug)]
pub struct EventPacket {
    pub node_id: u32,
    pub timestamp: u64, // seconds since epoch or local monotonic
    pub class: EventClass,
    pub confidence: f32,
    pub feature_summary: Vec<f32, 8>, // short, non-invertible
}

impl EventPacket {
    pub fn from_classification(c: Classification, fv: FeatureVector) -> Self {
        let mut summary = Vec::new();
        let _ = summary.push(fv.impulse_score);
        let _ = summary.push(fv.energy_ratio);
        let _ = summary.push(fv.spectral_centroid);
        let _ = summary.push(fv.modulation_depth);

        EventPacket {
            node_id: 0, // set from device config / eFuse
            timestamp: 0, // set from RTC
            class: c.class,
            confidence: c.confidence,
            feature_summary: summary,
        }
    }
}
