// SX1262 LoRa client — metadata packets only.
// Sliding-window duty-cycle accounting (structure only — no regulatory limits invented).

use crate::packet::EventPacket;
use byteorder::{ByteOrder, LittleEndian};
use heapless::Vec;

/// Sliding window of recent transmission airtime.
/// Window length and maximum airtime must be set from regional regulations
/// and real measurements before field use. Defaults here are structural only.
pub struct DutyCycleGuard {
    /// Circular buffer of (timestamp_ms, airtime_ms) samples
    entries: Vec<(u64, u32), 32>,
    /// Window length in ms (placeholder — replace with real value)
    window_ms: u64,
    /// Max cumulative airtime inside the window (placeholder — replace with real limit)
    max_airtime_ms: u32,
}

impl DutyCycleGuard {
    pub fn new() -> Self {
        DutyCycleGuard {
            entries: Vec::new(),
            window_ms: 3_600_000, // 1 h structural default — NOT a claim
            max_airtime_ms: 36_000, // structural 1% of 1 h — NOT a regulatory claim
        }
    }

    /// Record a transmission and return whether it was allowed.
    pub fn try_transmit(&mut self, now_ms: u64, airtime_ms: u32) -> bool {
        // Drop entries outside the window
        while let Some(&(ts, _)) = self.entries.first() {
            if now_ms.saturating_sub(ts) > self.window_ms {
                self.entries.remove(0);
            } else {
                break;
            }
        }

        let used: u32 = self.entries.iter().map(|(_, a)| *a).sum();
        if used.saturating_add(airtime_ms) > self.max_airtime_ms {
            return false;
        }

        if self.entries.len() == self.entries.capacity() {
            self.entries.remove(0);
        }
        let _ = self.entries.push((now_ms, airtime_ms));
        true
    }
}

static mut GUARD: DutyCycleGuard = DutyCycleGuard {
    entries: Vec::new(),
    window_ms: 3_600_000,
    max_airtime_ms: 36_000,
};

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

/// Structural airtime estimate. Replace with SX1262 symbol-time calculation
/// for the chosen SF/BW/CR before any regulatory compliance work.
pub fn estimate_airtime_ms(payload_len: usize) -> u32 {
    20 + (payload_len as u32) * 2
}

pub fn send_metadata_packet(pkt: &EventPacket) -> Result<(), ()> {
    let frame = serialize_packet(pkt);
    let airtime = estimate_airtime_ms(frame.len());
    let now_ms = 0u64; // TODO: replace with embassy_time or RTC millis

    // Safety: single-threaded embassy executor assumed for this scaffold
    let allowed = unsafe { GUARD.try_transmit(now_ms, airtime) };
    if !allowed {
        return Err(());
    }

    // TODO: SX1262 SPI TX sequence
    let _ = frame;
    Ok(())
}

pub fn init_sx1262() {}
pub fn radio_sleep() {}
