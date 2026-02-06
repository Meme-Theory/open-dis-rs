use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Link 11B Mode of Operation [UID 738] (SISO-REF-010 uid 738)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Link11bModeOfOperation {
    #[default]
    NoStatement = 0,
    FullTransmissionOfData = 1,
    LimitedTransmissionOfData = 2,
    ReceiveOnly = 3,
}

impl Link11bModeOfOperation {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::FullTransmissionOfData),
            2 => Some(Self::LimitedTransmissionOfData),
            3 => Some(Self::ReceiveOnly),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::FullTransmissionOfData => "Full Transmission of Data",
            Self::LimitedTransmissionOfData => "Limited Transmission of Data",
            Self::ReceiveOnly => "Receive only",
        }
    }
}


impl Marshal for Link11bModeOfOperation {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Link11bModeOfOperation {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for Link11bModeOfOperation {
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
        let original = Link11bModeOfOperation::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Link11bModeOfOperation::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Link11bModeOfOperation::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Link11bModeOfOperation::NoStatement);
    }
}
