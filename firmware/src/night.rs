// Night-mode gating.
// Prefer hardware light sensor; fallback to RTC schedule.

pub fn is_night() -> bool {
    // Placeholder: real implementation reads BH1750 / phototransistor
    // or consults RTC + configured dusk/dawn times.
    // Default policy: sample only when dark.
    true
}

pub fn force_day_mode_for_test() {
    // Test hook only
}
