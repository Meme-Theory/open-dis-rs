use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Link 11B Link State [UID 737] (SISO-REF-010 uid 737)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Link11bLinkState {
    #[default]
    NoStatement = 0,
    Inactive = 1,
    Ready = 2,
    Active = 3,
    Operational = 4,
}

impl Link11bLinkState {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Inactive),
            2 => Some(Self::Ready),
            3 => Some(Self::Active),
            4 => Some(Self::Operational),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::Inactive => "Inactive",
            Self::Ready => "Ready",
            Self::Active => "Active",
            Self::Operational => "Operational",
        }
    }
}


impl Marshal for Link11bLinkState {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Link11bLinkState {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for Link11bLinkState {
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
        let original = Link11bLinkState::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Link11bLinkState::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Link11bLinkState::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Link11bLinkState::NoStatement);
    }
}
