use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Surface Support Vessel Subcategories [UID 444] (SISO-REF-010 uid 444)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformSurfaceSupportVesselSubcategories {
    #[default]
    PlatformSupplyVessel = 1,
    TenderVessel = 2,
    Tugboat = 3,
    DiveSupportVessel = 4,
    Fireboat = 5,
    WellStimulationVessel = 6,
    AnchorHandlingTugSupplyVessel = 7,
    OffshoreConstructionVessel = 8,
    EmergencyResponseAndRescueVessel = 9,
}

impl PlatformSurfaceSupportVesselSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::PlatformSupplyVessel),
            2 => Some(Self::TenderVessel),
            3 => Some(Self::Tugboat),
            4 => Some(Self::DiveSupportVessel),
            5 => Some(Self::Fireboat),
            6 => Some(Self::WellStimulationVessel),
            7 => Some(Self::AnchorHandlingTugSupplyVessel),
            8 => Some(Self::OffshoreConstructionVessel),
            9 => Some(Self::EmergencyResponseAndRescueVessel),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::PlatformSupplyVessel => "Platform Supply Vessel",
            Self::TenderVessel => "Tender Vessel",
            Self::Tugboat => "Tugboat",
            Self::DiveSupportVessel => "Dive Support Vessel",
            Self::Fireboat => "Fireboat",
            Self::WellStimulationVessel => "Well Stimulation Vessel (WSV)",
            Self::AnchorHandlingTugSupplyVessel => "Anchor Handling Tug Supply Vessel (AHTS)",
            Self::OffshoreConstructionVessel => "Offshore Construction Vessel (OCV)",
            Self::EmergencyResponseAndRescueVessel => "Emergency Response and Rescue Vessel (ERRV)",
        }
    }
}


impl Marshal for PlatformSurfaceSupportVesselSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformSurfaceSupportVesselSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::PlatformSupplyVessel))
    }
}

impl PduSize for PlatformSurfaceSupportVesselSubcategories {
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
        let original = PlatformSurfaceSupportVesselSubcategories::PlatformSupplyVessel;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = PlatformSurfaceSupportVesselSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformSurfaceSupportVesselSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformSurfaceSupportVesselSubcategories::PlatformSupplyVessel);
    }
}
