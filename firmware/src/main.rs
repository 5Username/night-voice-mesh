// Night-Voice Mesh — Edge Firmware (Rust)
// Target: ESP32-C3 + INMP441 (I2S) + SX1262 LoRa
// Privacy-preserving: raw audio never leaves this binary.

#![no_std]
#![no_main]

// NOTE: This is an expanded scaffold for a real no_std target.
// Full embassy-esp / esp-hal initialization, I2S DMA, and LoRa driver
// will replace the placeholders once the board bring-up is complete.

use core::panic::PanicInfo;

mod dsp;
mod classifier;
mod night;
mod radio;
mod packet;

use classifier::{classify, EventClass};
use dsp::FeatureVector;
use packet::EventPacket;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Placeholder entry. On real hardware this becomes the embassy entry point
// with I2S RX, timer, and LoRa SPI tasks.
#[no_mangle]
pub extern "C" fn main() -> ! {
    // 1. Initialize clocks, GPIO, I2S for INMP441, SPI for SX1262
    // 2. Enter night-mode gate loop
    // 3. When night: sample short windows, extract features, classify
    // 4. If confidence high: build metadata packet and hand to radio
    // 5. Never keep or transmit raw PCM beyond the analysis window

    loop {
        if night::is_night() {
            // Simulated analysis window (real code uses DMA ring buffer)
            let features = dsp::extract_features(&[]);
            let result = classify(&features);
            if result.confidence >= classifier::threshold_for(result.class) {
                let pkt = EventPacket::from_classification(result, features);
                let _ = radio::send_metadata(&pkt);
            }
        }
        // Sleep / duty-cycle according to power budget (measured later)
    }
}
