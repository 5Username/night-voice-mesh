// INMP441 I2S microphone — ESP32-C3
// Short analysis windows only. Samples are discarded after feature extraction.

/// Configure I2S for INMP441 (Philips standard).
/// Call once during embassy init with the correct pins and DMA channels.
pub fn configure_i2s_for_inmp441() {
    // Typical mapping (adjust to PCB):
    // BCLK / SCK  -> GPIO4
    // WS   / LRCK -> GPIO5
    // DIN  / SD   -> GPIO6
    // Sample rate ~16 kHz, 16-bit or 32-bit left-justified / Philips.
}

/// Read one short window. On real hardware this waits on DMA.
pub fn read_window(buf: &mut [i16]) -> Result<(), ()> {
    if buf.is_empty() {
        return Err(());
    }
    // Scaffold: zero the buffer so no synthetic events are generated.
    for s in buf.iter_mut() {
        *s = 0;
    }
    Ok(())
}
