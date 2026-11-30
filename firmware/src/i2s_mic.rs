// INMP441 I2S microphone interface (ESP32-C3)
// Samples stay inside this module / short analysis window only.

/// Read a short window of samples into the provided buffer.
/// On real hardware this is fed by I2S DMA.
/// Returns Ok(()) when a full window is available.
pub fn read_window(buf: &mut [i16]) -> Result<(), ()> {
    // Scaffold: in real embassy task this would wait on a DMA notification
    // and copy from the ring buffer. Here we just indicate the contract.
    if buf.is_empty() {
        return Err(());
    }
    // Zero-fill for scaffold safety (no synthetic “fake events”)
    for s in buf.iter_mut() {
        *s = 0;
    }
    Ok(())
}

/// Configure I2S peripheral for INMP441 (Philips standard, left or right channel).
/// Called once at boot from the embassy init path.
pub fn configure_i2s_for_inmp441() {
    // Pins (example — adjust to actual PCB):
    // BCLK / SCK, WS / LRCLK, DIN / SD
    // Sample rate target ~16 kHz for voice/impulse balance vs CPU load.
}
