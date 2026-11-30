pub fn short_to_long_ratio(samples: &[i16]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    // Placeholder short-term vs longer-term energy ratio
    0.5
}

pub fn modulation_depth(samples: &[i16]) -> f32 {
    // Placeholder for envelope modulation depth (vehicle-class cue)
    0.0
}

pub fn zcr(samples: &[i16]) -> f32 {
    if samples.len() < 2 {
        return 0.0;
    }
    let mut crossings = 0u32;
    for w in samples.windows(2) {
        if (w[0] >= 0) != (w[1] >= 0) {
            crossings += 1;
        }
    }
    crossings as f32 / (samples.len() - 1) as f32
}
