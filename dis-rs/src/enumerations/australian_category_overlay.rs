use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Australian Category Overlay [UID 500] (SISO-REF-010 uid 500)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AustralianCategoryOverlay {
    #[default]
    AustralianArmy = 11,
    RoyalAustralianAirForce = 13,
    RoyalAustralianNavy = 14,
    AustralianSpecialOperationsCommand = 30,
    AustralianDepartmentOfHomeAffairs = 51,
    AustralianFederalPolice = 52,
}

impl AustralianCategoryOverlay {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            11 => Some(Self::AustralianArmy),
            13 => Some(Self::RoyalAustralianAirForce),
            14 => Some(Self::RoyalAustralianNavy),
            30 => Some(Self::AustralianSpecialOperationsCommand),
            51 => Some(Self::AustralianDepartmentOfHomeAffairs),
            52 => Some(Self::AustralianFederalPolice),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::AustralianArmy => "Australian Army",
            Self::RoyalAustralianAirForce => "Royal Australian Air Force (RAAF)",
            Self::RoyalAustralianNavy => "Royal Australian Navy (RAN)",
            Self::AustralianSpecialOperationsCommand => "Australian Special Operations Command (SOCOMD)",
            Self::AustralianDepartmentOfHomeAffairs => "Australian Department of Home Affairs",
            Self::AustralianFederalPolice => "Australian Federal Police (AFP)",
        }
    }
}


impl Marshal for AustralianCategoryOverlay {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AustralianCategoryOverlay {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::AustralianArmy))
    }
}

impl PduSize for AustralianCategoryOverlay {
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
        let original = AustralianCategoryOverlay::AustralianArmy;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [11]);
        let decoded = AustralianCategoryOverlay::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AustralianCategoryOverlay::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AustralianCategoryOverlay::AustralianArmy);
    }
}
