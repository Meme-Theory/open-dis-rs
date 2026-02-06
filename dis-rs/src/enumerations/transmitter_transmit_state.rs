use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Transmitter-Transmit State [UID 164] (SISO-REF-010 uid 164)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TransmitterTransmitState {
    #[default]
    Off = 0,
    OnButNotTransmitting = 1,
    OnAndTransmitting = 2,
}

impl TransmitterTransmitState {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Off),
            1 => Some(Self::OnButNotTransmitting),
            2 => Some(Self::OnAndTransmitting),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::OnButNotTransmitting => "On but not transmitting",
            Self::OnAndTransmitting => "On and transmitting",
        }
    }
}


impl Marshal for TransmitterTransmitState {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TransmitterTransmitState {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Off))
    }
}

impl PduSize for TransmitterTransmitState {
    fn marshalled_size(&self) -> usize {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = TransmitterTransmitState::Off;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TransmitterTransmitState::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TransmitterTransmitState::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TransmitterTransmitState::Off);
    }
}
