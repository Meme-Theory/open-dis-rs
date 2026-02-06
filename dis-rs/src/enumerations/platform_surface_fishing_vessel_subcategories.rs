use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Surface Fishing Vessel Subcategories [UID 447] (SISO-REF-010 uid 447)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformSurfaceFishingVesselSubcategories {
    #[default]
    SmallFishingVessel = 1,
    MediumFishingVessel = 2,
    LargeFishingVessel = 3,
    FishProcessingVessel = 4,
    MastedFishingVessel = 5,
}

impl PlatformSurfaceFishingVesselSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::SmallFishingVessel),
            2 => Some(Self::MediumFishingVessel),
            3 => Some(Self::LargeFishingVessel),
            4 => Some(Self::FishProcessingVessel),
            5 => Some(Self::MastedFishingVessel),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SmallFishingVessel => "Small Fishing Vessel (up to 26ft/7.9m)",
            Self::MediumFishingVessel => "Medium Fishing Vessel (up to 65ft/19.8m)",
            Self::LargeFishingVessel => "Large Fishing Vessel (greater than 65ft/19.8m)",
            Self::FishProcessingVessel => "Fish Processing Vessel",
            Self::MastedFishingVessel => "Masted Fishing Vessel",
        }
    }
}


impl Marshal for PlatformSurfaceFishingVesselSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformSurfaceFishingVesselSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::SmallFishingVessel))
    }
}

impl PduSize for PlatformSurfaceFishingVesselSubcategories {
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
        let original = PlatformSurfaceFishingVesselSubcategories::SmallFishingVessel;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = PlatformSurfaceFishingVesselSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformSurfaceFishingVesselSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformSurfaceFishingVesselSubcategories::SmallFishingVessel);
    }
}
