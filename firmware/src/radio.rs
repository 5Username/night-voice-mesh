// Thin client for SX1262 LoRa.
// Sends only metadata packets. No audio capability.

use crate::packet::EventPacket;

pub fn send_metadata(_pkt: &EventPacket) -> Result<(), ()> {
    // Placeholder for SX1262 SPI driver + simple broadcast / mesh header.
    // Real code will include duty-cycle limits and CAD for channel activity.
    Ok(())
}

pub fn radio_sleep() {
    // Enter lowest power radio state between transmissions
}
