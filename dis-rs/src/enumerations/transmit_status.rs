use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Transmit Status [UID 592] (SISO-REF-010 uid 592)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TransmitStatus {
    #[default]
    PowerOff = 0,
    OnAndNotTransmitting = 1,
    OnAndTransmitting = 2,
    Muted = 3,
}

impl TransmitStatus {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::PowerOff),
            1 => Some(Self::OnAndNotTransmitting),
            2 => Some(Self::OnAndTransmitting),
            3 => Some(Self::Muted),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::PowerOff => "Power Off",
            Self::OnAndNotTransmitting => "On and Not Transmitting",
            Self::OnAndTransmitting => "On and Transmitting",
            Self::Muted => "Muted",
        }
    }
}


impl Marshal for TransmitStatus {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TransmitStatus {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::PowerOff))
    }
}

impl PduSize for TransmitStatus {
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
        let original = TransmitStatus::PowerOff;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TransmitStatus::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TransmitStatus::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TransmitStatus::PowerOff);
    }
}
