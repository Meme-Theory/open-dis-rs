use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Packet Manipulation Type [UID 692] (SISO-REF-010 uid 692)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberPacketManipulationType {
    #[default]
    Duplication = 1,
    Corruption = 2,
    Reordering = 3,
    Dropped = 4,
}

impl CyberPacketManipulationType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Duplication),
            2 => Some(Self::Corruption),
            3 => Some(Self::Reordering),
            4 => Some(Self::Dropped),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Duplication => "Duplication",
            Self::Corruption => "Corruption",
            Self::Reordering => "Reordering",
            Self::Dropped => "Dropped",
        }
    }
}


impl Marshal for CyberPacketManipulationType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberPacketManipulationType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Duplication))
    }
}

impl PduSize for CyberPacketManipulationType {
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
        let original = CyberPacketManipulationType::Duplication;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberPacketManipulationType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberPacketManipulationType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberPacketManipulationType::Duplication);
    }
}
