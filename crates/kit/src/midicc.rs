//! MIDI channel-message helpers for engines (J4): 14-bit controllers from MSB/LSB pairs,
//! pitch bend and song position as numbers.
//!
//! A 14-bit controller sends its MSB on CC n (0..31) and its LSB on CC n + 32. The value
//! changes on the MSB (LSB reset to 0, as most senders send MSB then LSB); an LSB that
//! follows refines it. A 7-bit sender never sends the LSB, so its values are MSB × 128.

/// One 14-bit controller (CC `msb_cc` and `msb_cc + 32`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cc14 {
    msb_cc: u8,
    msb: u8,
    lsb: u8,
}

impl Cc14 {
    /// `msb_cc` in 0..=31.
    pub const fn new(msb_cc: u8) -> Self {
        Self {
            msb_cc: msb_cc & 31,
            msb: 0,
            lsb: 0,
        }
    }

    /// Feed a control change; `Some(value)` (0..=16383) when it is this controller's.
    pub fn control(&mut self, cc: u8, value: u8) -> Option<u16> {
        if cc == self.msb_cc {
            self.msb = value & 0x7F;
            self.lsb = 0;
        } else if cc == self.msb_cc + 32 {
            self.lsb = value & 0x7F;
        } else {
            return None;
        }
        Some(self.value())
    }

    pub fn value(&self) -> u16 {
        (u16::from(self.msb) << 7) | u16::from(self.lsb)
    }

    /// The value as 0..=1.
    pub fn unit(&self) -> f32 {
        f32::from(self.value()) / 16383.0
    }
}

/// Pitch bend data bytes to −1..=1 (8192 = centre; the top is 8191 steps up).
pub fn bend(d1: u8, d2: u8) -> f32 {
    let v = ((i32::from(d2 & 0x7F) << 7) | i32::from(d1 & 0x7F)) - 8192;
    (v as f32 / if v < 0 { 8192.0 } else { 8191.0 }).clamp(-1.0, 1.0)
}

/// Song position data bytes to sixteenth notes from the song's start.
pub fn song_position(d1: u8, d2: u8) -> u16 {
    (u16::from(d2 & 0x7F) << 7) | u16::from(d1 & 0x7F)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn msb_then_lsb_gives_fourteen_bits() {
        let mut c = Cc14::new(1);
        assert_eq!(c.control(7, 100), None);
        assert_eq!(c.control(1, 64), Some(64 << 7));
        assert_eq!(c.control(33, 5), Some((64 << 7) | 5));
        // A new MSB resets the LSB; a 7-bit sender gives MSB × 128.
        assert_eq!(c.control(1, 127), Some(127 << 7));
        assert_eq!(c.control(33, 127), Some(16383));
        assert_eq!(c.unit(), 1.0);
    }

    #[test]
    fn bend_and_song_position() {
        assert_eq!(bend(0, 64), 0.0);
        assert_eq!(bend(0, 0), -1.0);
        assert_eq!(bend(127, 127), 1.0);
        assert_eq!(song_position(16, 1), 144);
    }
}
