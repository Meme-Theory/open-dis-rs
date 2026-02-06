use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-Camouflage Type [UID 384] (SISO-REF-010 uid 384)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceCamouflageType {
    #[default]
    DesertCamouflage = 0,
    WinterCamouflage = 1,
    ForestCamouflage = 2,
    Other = 3,
}

impl AppearanceCamouflageType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::DesertCamouflage),
            1 => Some(Self::WinterCamouflage),
            2 => Some(Self::ForestCamouflage),
            3 => Some(Self::Other),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::DesertCamouflage => "Desert Camouflage",
            Self::WinterCamouflage => "Winter Camouflage",
            Self::ForestCamouflage => "Forest Camouflage",
            Self::Other => "Other",
        }
    }
}


impl Marshal for AppearanceCamouflageType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceCamouflageType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::DesertCamouflage))
    }
}

impl PduSize for AppearanceCamouflageType {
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
        let original = AppearanceCamouflageType::DesertCamouflage;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceCamouflageType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceCamouflageType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceCamouflageType::DesertCamouflage);
    }
}
