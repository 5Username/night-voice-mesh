// Night-Voice Mesh — Edge Firmware
// Target: ESP32-C3 + INMP441 (I2S) + SX1262
// Embassy-style async skeleton. Raw audio never leaves the node.

#![no_std]
#![no_main]

use core::panic::PanicInfo;

mod dsp;
mod classifier;
mod night;
mod radio;
mod packet;
mod i2s_mic;

use classifier::{classify, EventClass};
use dsp::FeatureVector;
use packet::EventPacket;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// ---------------------------------------------------------------------------
// Embassy-style entry (structure only — replace with real #[embassy_executor::main]
// and Spawner once esp-hal / embassy-esp are wired)
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn main() -> ! {
    // Real bring-up sequence (documented for the next hardware step):
    // 1. esp_hal::init + clocks
    // 2. Spawn embassy tasks: i2s_rx_task, night_gate_task, radio_tx_task, analysis_task
    // 3. I2S configured for INMP441 (PHILIPS standard, 16/32-bit, ~16 kHz)
    // 4. SX1262 on SPI + busy/dio pins
    // 5. Shared channels (embassy-sync) for feature vectors and outbound packets

    // Scaffold main loop that mirrors the intended task graph
    let mut local_window = [0i16; 512]; // short analysis window only

    loop {
        if !night::is_night() {
            // Duty-cycle / deep sleep path (measured later)
            continue;
        }

        // --- I2S RX (placeholder) -----------------------------------------
        // Real code: DMA into a ring buffer, copy a short window, discard rest.
        if i2s_mic::read_window(&mut local_window).is_ok() {
            let features = dsp::extract_features(&local_window);
            let result = classify(&features);

            if result.confidence >= classifier::threshold_for(result.class)
                && result.class != EventClass::None
            {
                let pkt = EventPacket::from_classification(result, features);
                // Hand metadata-only packet to radio task
                let _ = radio::send_metadata_packet(&pkt);
            }
        }

        // Clear window so raw samples do not linger
        local_window.fill(0);
    }
}
