// Night-Voice Mesh — Edge Firmware (Rust)
// Privacy-preserving acoustic event detection.
// Raw audio never leaves this binary.

#![no_std]
#![no_main]

// This is a scaffold. Real entry point, HAL, and interrupt-driven ADC will be
// filled once the target MCU is chosen.

// High-level responsibilities:
// 1. Night-mode gating (light sensor or schedule)
// 2. Continuous local sampling into a short ring buffer
// 3. DSP feature extraction (impulse, harmonic/modulation, voice-activity anomaly)
// 4. Lightweight on-device classifier
// 5. Confidence-gated metadata packet emission to the mesh radio
// 6. Never buffer or transmit raw PCM beyond the local analysis window

fn main() -> ! {
    // Placeholder. Replace with proper embedded entry.
    loop {}
}
