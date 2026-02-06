use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Transmission Indicator [UID 372] (SISO-REF-010 uid 372)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TransmissionIndicator {
    #[default]
    NoStatement = 0,
    OriginalInterrogation = 1,
    InterrogationReply = 2,
    SquitterTransmission = 3,
}

impl TransmissionIndicator {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::OriginalInterrogation),
            2 => Some(Self::InterrogationReply),
            3 => Some(Self::SquitterTransmission),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::OriginalInterrogation => "Original Interrogation",
            Self::InterrogationReply => "Interrogation Reply",
            Self::SquitterTransmission => "Squitter Transmission",
        }
    }
}


impl Marshal for TransmissionIndicator {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TransmissionIndicator {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for TransmissionIndicator {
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
        let original = TransmissionIndicator::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TransmissionIndicator::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TransmissionIndicator::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TransmissionIndicator::NoStatement);
    }
}
