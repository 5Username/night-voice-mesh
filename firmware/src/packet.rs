// Metadata-only event packet.

use crate::classifier::{Classification, EventClass};
use crate::dsp::FeatureVector;
use heapless::Vec;

#[derive(Clone, Debug)]
pub struct EventPacket {
    pub node_id: u32,
    pub timestamp: u64,
    pub class: EventClass,
    pub confidence: f32,
    pub feature_summary: Vec<f32, 8>,
}

impl EventPacket {
    pub fn from_classification(c: Classification, fv: FeatureVector) -> Self {
        let mut summary: Vec<f32, 8> = Vec::new();
        let _ = summary.push(fv.impulse_score);
        let _ = summary.push(fv.energy_ratio);
        let _ = summary.push(fv.spectral_centroid);
        let _ = summary.push(fv.modulation_depth);

        EventPacket {
            node_id: 0, // TODO: from eFuse / config
            timestamp: 0, // TODO: from RTC
            class: c.class,
            confidence: c.confidence,
            feature_summary: summary,
        }
    }
}
