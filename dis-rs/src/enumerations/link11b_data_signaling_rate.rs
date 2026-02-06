use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Link 11B Data Signaling Rate [UID 740] (SISO-REF-010 uid 740)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Link11bDataSignalingRate {
    #[default]
    NoStatement = 0,
    NotUsed = 1,
    NotUsed2 = 2,
    _1200Bps = 3,
    _2400Bps = 4,
    _600Bps = 5,
}

impl Link11bDataSignalingRate {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::NotUsed),
            2 => Some(Self::NotUsed2),
            3 => Some(Self::_1200Bps),
            4 => Some(Self::_2400Bps),
            5 => Some(Self::_600Bps),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::NotUsed => "Not Used",
            Self::NotUsed2 => "Not Used",
            Self::_1200Bps => "1200 bps",
            Self::_2400Bps => "2400 bps",
            Self::_600Bps => "600 bps",
        }
    }
}


impl Marshal for Link11bDataSignalingRate {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Link11bDataSignalingRate {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for Link11bDataSignalingRate {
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
        let original = Link11bDataSignalingRate::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Link11bDataSignalingRate::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Link11bDataSignalingRate::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Link11bDataSignalingRate::NoStatement);
    }
}
