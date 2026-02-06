use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IO Effects Record-IO Link Type [UID 291] (SISO-REF-010 uid 291)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IoEffectsRecordIoLinkType {
    #[default]
    NoStatement = 0,
    LogicalLink = 1,
    PhysicalNode = 2,
    PhysicalLink = 3,
}

impl IoEffectsRecordIoLinkType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::LogicalLink),
            2 => Some(Self::PhysicalNode),
            3 => Some(Self::PhysicalLink),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::LogicalLink => "Logical Link",
            Self::PhysicalNode => "Physical Node",
            Self::PhysicalLink => "Physical Link",
        }
    }
}


impl Marshal for IoEffectsRecordIoLinkType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IoEffectsRecordIoLinkType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for IoEffectsRecordIoLinkType {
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
        let original = IoEffectsRecordIoLinkType::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IoEffectsRecordIoLinkType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IoEffectsRecordIoLinkType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IoEffectsRecordIoLinkType::NoStatement);
    }
}
