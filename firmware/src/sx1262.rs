// SX1262 driver structure for Night-Voice Mesh
// Metadata TX only. Duty-cycle must be enforced by the caller (radio.rs).
// This is still a structured skeleton — replace register sequences with a
// verified open driver or full implementation during board bring-up.

#![allow(dead_code)]

pub const CMD_SET_STANDBY: u8 = 0x80;
pub const CMD_SET_TX: u8 = 0x83;
pub const CMD_SET_RX: u8 = 0x82;
pub const CMD_WRITE_BUFFER: u8 = 0x0E;
pub const CMD_READ_BUFFER: u8 = 0x1E;
pub const CMD_SET_PACKET_PARAMS: u8 = 0x8C;
pub const CMD_SET_MODULATION_PARAMS: u8 = 0x8B;
pub const CMD_SET_RF_FREQUENCY: u8 = 0x86;
pub const CMD_SET_PACKET_TYPE: u8 = 0x8A;
pub const CMD_SET_SLEEP: u8 = 0x84;
pub const CMD_GET_STATUS: u8 = 0xC0;
pub const CMD_SET_DIO_IRQ_PARAMS: u8 = 0x08;

/// Configuration that must be filled from the target region and measured airtime.
/// Do not use placeholder numbers for real transmissions.
#[derive(Clone, Copy)]
pub struct LoRaConfig {
    pub frequency_hz: u32,
    pub spreading_factor: u8, // 5–12
    pub bandwidth_hz: u32,
    pub coding_rate: u8,    // 1–4 → 4/5 .. 4/8
    pub preamble_len: u16,
    pub power_dbm: i8,
}

impl Default for LoRaConfig {
    fn default() -> Self {
        // Intentionally neutral — operator must set legal values for the jurisdiction.
        LoRaConfig {
            frequency_hz: 0,
            spreading_factor: 7,
            bandwidth_hz: 125_000,
            coding_rate: 1,
            preamble_len: 8,
            power_dbm: 14,
        }
    }
}

pub struct Sx1262 {
    pub initialized: bool,
    pub config: LoRaConfig,
}

impl Sx1262 {
    pub fn new(config: LoRaConfig) -> Self {
        Self {
            initialized: false,
            config,
        }
    }

    /// Perform reset + basic standby + packet type = LoRa.
    /// Real implementation drives RESET, waits BUSY, sends SPI commands.
    pub fn init(&mut self) -> Result<(), ()> {
        if self.config.frequency_hz == 0 {
            // Refuse to start without an explicit frequency (regulatory safety).
            return Err(());
        }
        // TODO: SPI sequences
        self.initialized = true;
        Ok(())
    }

    pub fn transmit(&mut self, payload: &[u8]) -> Result<(), ()> {
        if !self.initialized || payload.is_empty() || payload.len() > 64 {
            return Err(());
        }
        // TODO:
        // 1. Wait BUSY clear
        // 2. WriteBuffer
        // 3. SetPacketParams (explicit header, CRC on, IQ standard)
        // 4. SetTx with timeout
        // 5. Wait TxDone IRQ or timeout
        // 6. Clear IRQs
        let _ = payload;
        Ok(())
    }

    pub fn sleep(&mut self) {
        // SetSleep
        self.initialized = false;
    }
}
