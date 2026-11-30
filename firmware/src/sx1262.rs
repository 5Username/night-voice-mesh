// SX1262 register / command level stubs.
// Intended to be replaced by or layered on top of an existing open driver crate
// (e.g. community sx126x crates) once the exact dependency is pinned.

#![allow(dead_code)]

pub const CMD_SET_STANDBY: u8 = 0x80;
pub const CMD_SET_TX: u8 = 0x83;
pub const CMD_SET_RX: u8 = 0x82;
pub const CMD_WRITE_BUFFER: u8 = 0x0E;
pub const CMD_SET_PACKET_PARAMS: u8 = 0x8C;

/// Minimal driver state.
pub struct Sx1262 {
    // SPI device handle would live here
    pub initialized: bool,
}

impl Sx1262 {
    pub fn new() -> Self {
        Self { initialized: false }
    }

    pub fn init(&mut self) -> Result<(), ()> {
        // Reset pulse, set standby, configure packet type = LoRa, set frequency, etc.
        self.initialized = true;
        Ok(())
    }

    pub fn transmit(&mut self, _payload: &[u8]) -> Result<(), ()> {
        if !self.initialized {
            return Err(());
        }
        // WriteBuffer → SetPacketParams → SetTx → wait done
        Ok(())
    }

    pub fn sleep(&mut self) {
        // SetSleep command
    }
}
