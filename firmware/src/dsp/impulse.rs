// Impulse / gunshot-class onset detector.
// Uses energy rise and basic spectral flatness ideas.
// No model numbers or claimed detection rates.

pub fn detect_impulse(samples: &[i16]) -> f32 {
    if samples.len() < 32 {
        return 0.0;
    }
    // Placeholder: compute peak-to-average and rise slope on absolute values.
    // Real implementation will use a short FIR or simple differentiator.
    let mut max_abs = 0i32;
    let mut sum = 0i64;
    for &s in samples {
        let a = (s as i32).abs();
        if a > max_abs {
            max_abs = a;
        }
        sum += a as i64;
    }
    let avg = (sum / samples.len() as i64) as f32;
    if avg < 1.0 {
        return 0.0;
    }
    (max_abs as f32 / avg).min(20.0) / 20.0
}
