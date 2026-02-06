use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Surface Other Vessels Subcategories [UID 448] (SISO-REF-010 uid 448)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformSurfaceOtherVesselsSubcategories {
    #[default]
    GoFastBoat = 1,
    ResearchVessel = 2,
    HydrofoilVessel = 3,
    CableLayerVessel = 4,
    DredgerVessel = 5,
    JunkDhowVessel = 6,
    Catamaran = 7,
    Pontoon = 8,
    PersonalWaterCraft = 9,
    RefugeeRaft = 10,
    Lightship = 11,
    LawEnforcementVessel = 12,
    PilotVessel = 13,
}

impl PlatformSurfaceOtherVesselsSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::GoFastBoat),
            2 => Some(Self::ResearchVessel),
            3 => Some(Self::HydrofoilVessel),
            4 => Some(Self::CableLayerVessel),
            5 => Some(Self::DredgerVessel),
            6 => Some(Self::JunkDhowVessel),
            7 => Some(Self::Catamaran),
            8 => Some(Self::Pontoon),
            9 => Some(Self::PersonalWaterCraft),
            10 => Some(Self::RefugeeRaft),
            11 => Some(Self::Lightship),
            12 => Some(Self::LawEnforcementVessel),
            13 => Some(Self::PilotVessel),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::GoFastBoat => "Go-Fast Boat",
            Self::ResearchVessel => "Research Vessel",
            Self::HydrofoilVessel => "Hydrofoil Vessel",
            Self::CableLayerVessel => "Cable Layer Vessel",
            Self::DredgerVessel => "Dredger Vessel",
            Self::JunkDhowVessel => "Junk/Dhow Vessel",
            Self::Catamaran => "Catamaran",
            Self::Pontoon => "Pontoon",
            Self::PersonalWaterCraft => "Personal Water Craft",
            Self::RefugeeRaft => "Refugee Raft",
            Self::Lightship => "Lightship",
            Self::LawEnforcementVessel => "Law Enforcement Vessel",
            Self::PilotVessel => "Pilot Vessel",
        }
    }
}


impl Marshal for PlatformSurfaceOtherVesselsSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformSurfaceOtherVesselsSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::GoFastBoat))
    }
}

impl PduSize for PlatformSurfaceOtherVesselsSubcategories {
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
        let original = PlatformSurfaceOtherVesselsSubcategories::GoFastBoat;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = PlatformSurfaceOtherVesselsSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformSurfaceOtherVesselsSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformSurfaceOtherVesselsSubcategories::GoFastBoat);
    }
}
