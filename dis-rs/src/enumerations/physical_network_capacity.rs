use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Physical Network Capacity [UID 765] (SISO-REF-010 uid 765)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PhysicalNetworkCapacity {
    #[default]
    NoStatement = 0,
    Small = 1,
    Medium = 2,
    Large = 3,
    VeryLarge = 4,
    Infinite = 5,
}

impl PhysicalNetworkCapacity {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Small),
            2 => Some(Self::Medium),
            3 => Some(Self::Large),
            4 => Some(Self::VeryLarge),
            5 => Some(Self::Infinite),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::Small => "Small (less than 100 kbps)",
            Self::Medium => "Medium (100 kbps to 100 mbps)",
            Self::Large => "Large (100 mbps to 1 gbps)",
            Self::VeryLarge => "Very Large (1 gbps too 1 tbps)",
            Self::Infinite => "Infinite",
        }
    }
}


impl Marshal for PhysicalNetworkCapacity {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PhysicalNetworkCapacity {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for PhysicalNetworkCapacity {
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
        let original = PhysicalNetworkCapacity::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PhysicalNetworkCapacity::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PhysicalNetworkCapacity::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PhysicalNetworkCapacity::NoStatement);
    }
}
