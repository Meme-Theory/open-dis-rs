use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Surveillance Control Modifier [UID 769] (SISO-REF-010 uid 769)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SurveillanceControlModifier {
    #[default]
    NoChange = 0,
    SectorSearch = 1,
    HeightFind = 2,
    EmissionsControlCommandOn = 3,
    EmissionsControlCommandOff = 4,
    EmissionsControlConditionalRadiate = 5,
    EmissionsControlCooperativeRadiate = 6,
    LocalControl = 99,
}

impl SurveillanceControlModifier {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoChange),
            1 => Some(Self::SectorSearch),
            2 => Some(Self::HeightFind),
            3 => Some(Self::EmissionsControlCommandOn),
            4 => Some(Self::EmissionsControlCommandOff),
            5 => Some(Self::EmissionsControlConditionalRadiate),
            6 => Some(Self::EmissionsControlCooperativeRadiate),
            99 => Some(Self::LocalControl),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoChange => "No Change",
            Self::SectorSearch => "Sector Search",
            Self::HeightFind => "Height Find",
            Self::EmissionsControlCommandOn => "Emissions Control: Command On",
            Self::EmissionsControlCommandOff => "Emissions Control: Command Off",
            Self::EmissionsControlConditionalRadiate => "Emissions Control: Conditional Radiate",
            Self::EmissionsControlCooperativeRadiate => "Emissions Control: Cooperative Radiate",
            Self::LocalControl => "Local Control",
        }
    }
}


impl Marshal for SurveillanceControlModifier {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SurveillanceControlModifier {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoChange))
    }
}

impl PduSize for SurveillanceControlModifier {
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
        let original = SurveillanceControlModifier::NoChange;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SurveillanceControlModifier::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SurveillanceControlModifier::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SurveillanceControlModifier::NoChange);
    }
}
