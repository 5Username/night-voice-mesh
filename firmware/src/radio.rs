// Radio façade: serialization + duty-cycle guard + SX1262 TX
// Regulatory limits must be supplied by the integrator for the target band/region.

use crate::packet::EventPacket;
use crate::sx1262::{LoRaConfig, Sx1262};
use byteorder::{ByteOrder, LittleEndian};
use heapless::Vec;

pub struct DutyCycleGuard {
    entries: Vec<(u64, u32), 32>,
    window_ms: u64,
    max_airtime_ms: u32,
}

impl DutyCycleGuard {
    /// Create a guard. `window_ms` and `max_airtime_ms` MUST come from
    /// the applicable regional regulation and measured airtime, not from defaults.
    pub fn new(window_ms: u64, max_airtime_ms: u32) -> Self {
        DutyCycleGuard {
            entries: Vec::new(),
            window_ms,
            max_airtime_ms,
        }
    }

    pub fn try_transmit(&mut self, now_ms: u64, airtime_ms: u32) -> bool {
        while let Some(&(ts, _)) = self.entries.first() {
            if now_ms.saturating_sub(ts) > self.window_ms {
                let _ = self.entries.remove(0);
            } else {
                break;
            }
        }
        let used: u32 = self.entries.iter().map(|(_, a)| *a).sum();
        if used.saturating_add(airtime_ms) > self.max_airtime_ms {
            return false;
        }
        if self.entries.len() == self.entries.capacity() {
            let _ = self.entries.remove(0);
        }
        let _ = self.entries.push((now_ms, airtime_ms));
        true
    }
}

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

/// Airtime estimation must be replaced with the real SX1262 formula
/// for the configured SF / BW / CR before field use.
pub fn estimate_airtime_ms(payload_len: usize, _cfg: &LoRaConfig) -> u32 {
    20 + (payload_len as u32) * 2 // structural only
}

pub struct Radio {
    pub sx: Sx1262,
    pub guard: DutyCycleGuard,
}

impl Radio {
    pub fn new(cfg: LoRaConfig, window_ms: u64, max_airtime_ms: u32) -> Self {
        Radio {
            sx: Sx1262::new(cfg),
            guard: DutyCycleGuard::new(window_ms, max_airtime_ms),
        }
    }

    pub fn init(&mut self) -> Result<(), ()> {
        self.sx.init()
    }

    pub fn send_metadata(&mut self, pkt: &EventPacket, now_ms: u64) -> Result<(), ()> {
        let frame = serialize_packet(pkt);
        let airtime = estimate_airtime_ms(frame.len(), &self.sx.config);
        if !self.guard.try_transmit(now_ms, airtime) {
            return Err(()); // duty-cycle limited
        }
        self.sx.transmit(&frame)
    }
}
