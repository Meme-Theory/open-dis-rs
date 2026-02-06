use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Physical Network Latency [UID 766] (SISO-REF-010 uid 766)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PhysicalNetworkLatency {
    #[default]
    NoStatement = 0,
    Instantaneous = 1,
    Small = 2,
    Medium = 3,
    Large = 4,
    VeryLarge = 5,
    Huge = 6,
}

impl PhysicalNetworkLatency {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Instantaneous),
            2 => Some(Self::Small),
            3 => Some(Self::Medium),
            4 => Some(Self::Large),
            5 => Some(Self::VeryLarge),
            6 => Some(Self::Huge),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::Instantaneous => "Instantaneous (no latency)",
            Self::Small => "Small (less than 2% latency over ideal)",
            Self::Medium => "Medium (2% to 10% latency over ideal)",
            Self::Large => "Large (10% to 50% latency over ideal)",
            Self::VeryLarge => "Very Large (50% to 250% latency over ideal)",
            Self::Huge => "Huge (250% to 2000% latency over ideal)",
        }
    }
}


impl Marshal for PhysicalNetworkLatency {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PhysicalNetworkLatency {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for PhysicalNetworkLatency {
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
        let original = PhysicalNetworkLatency::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PhysicalNetworkLatency::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PhysicalNetworkLatency::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PhysicalNetworkLatency::NoStatement);
    }
}
