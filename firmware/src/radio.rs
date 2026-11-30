// SX1262 LoRa driver client — metadata packets only.

use crate::packet::EventPacket;
use byteorder::{LittleEndian, ByteOrder};
use heapless::Vec;

/// Serialize a metadata packet into a compact binary form suitable for LoRa.
pub fn serialize_packet(pkt: &EventPacket) -> Vec<u8, 64> {
    let mut buf: Vec<u8, 64> = Vec::new();
    // Very compact header: node_id (u32), timestamp (u64), class (u8), confidence (u16 fixed),
    // feature count + features (f32 truncated or q-format later).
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
    // Feature summary (up to 4 for airtime)
    let n = pkt.feature_summary.len().min(4) as u8;
    let _ = buf.push(n);
    for i in 0..n as usize {
        let mut fbytes = [0u8; 4];
        LittleEndian::write_f32(&mut fbytes, pkt.feature_summary[i]);
        let _ = buf.extend_from_slice(&fbytes);
    }
    buf
}

/// Transmit a metadata packet via SX1262.
/// Real implementation: SPI transaction, set packet params, wait for TX done / timeout.
pub fn send_metadata_packet(pkt: &EventPacket) -> Result<(), ()> {
    let _air_frame = serialize_packet(pkt);
    // TODO: sx1262_tx(&_air_frame)
    // Duty-cycle and CAD checks belong here.
    Ok(())
}

pub fn radio_sleep() {
    // SX1262 sleep command
}

pub fn init_sx1262() {
    // SPI + reset + busy pin setup
}
