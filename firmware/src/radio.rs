// SX1262 LoRa client — metadata packets only.
// Includes structural airtime estimation and duty-cycle guard hooks.
// No performance numbers are claimed; constants are placeholders for measurement.

use crate::packet::EventPacket;
use byteorder::{ByteOrder, LittleEndian};
use heapless::Vec;

/// Serialize metadata into a compact frame.
pub fn serialize_packet(pkt: &EventPacket) -> Vec<u8, 64> {
    let mut buf: Vec<u8, 64> = Vec::new();
    let _ = buf.extend_from_slice(&pkt.node_id.to_le_bytes());
    let _ = buf.extend_from_slice(&pkt.timestamp.to_le_bytes());
    let class_u8 = match pkt.class {
        crate::classifier::EventClass::GunshotLike => 1u8,
        crate::classifier::EventClass::Vehicle => 2u8,
        crate::classifier::EventClass::UnusualVoiceActivity => 3u8,
        crate::classifier::EventClass::None => 0u8,
    };
    let _ = buf.push(class_u8);
    let conf_q = (pkt.confidence.clamp(0.0, 1.0) * 1000.0) as u16;
    let mut conf_bytes = [0u8; 2];
    LittleEndian::write_u16(&mut conf_bytes, conf_q);
    let _ = buf.extend_from_slice(&conf_bytes);
    let n = pkt.feature_summary.len().min(4) as u8;
    let _ = buf.push(n);
    for i in 0..n as usize {
        let mut fbytes = [0u8; 4];
        LittleEndian::write_f32(&mut fbytes, pkt.feature_summary[i]);
        let _ = buf.extend_from_slice(&fbytes);
    }
    buf
}

/// Placeholder airtime estimate in milliseconds for a given payload length.
/// Real implementation must use the SX1262 symbol time formulas for the
/// chosen SF / BW / CR and local regulatory limits. Do not treat this as accurate.
pub fn estimate_airtime_ms(payload_len: usize) -> u32 {
    // Structural placeholder only — replace with measured / calculated value.
    20 + (payload_len as u32) * 2
}

/// Duty-cycle / airtime guard.
/// Returns true if transmission is currently allowed.
/// Real version tracks a sliding window of recent airtime against the
/// regional limit (e.g. 1% or 10% depending on band and jurisdiction).
pub fn duty_cycle_allows(_airtime_ms: u32) -> bool {
    // Scaffold: always allow. Replace with real accounting before field use.
    true
}

pub fn send_metadata_packet(pkt: &EventPacket) -> Result<(), ()> {
    let frame = serialize_packet(pkt);
    let airtime = estimate_airtime_ms(frame.len());
    if !duty_cycle_allows(airtime) {
        return Err(()); // defer / drop according to policy
    }
    // TODO: actual SX1262 SPI sequence:
    //  - wait BUSY
    //  - write buffer
    //  - set packet params
    //  - TX
    //  - wait PCDE / timeout
    //  - clear IRQs
    let _ = frame;
    let _ = airtime;
    Ok(())
}

pub fn init_sx1262() {
    // SPI, NSS, BUSY, DIO1, RESET configuration
}

pub fn radio_sleep() {
    // SX1262 SetSleep
}
