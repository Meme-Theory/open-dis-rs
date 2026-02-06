use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Space Category [UID 13] (SISO-REF-010 uid 13)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformSpaceCategory {
    #[default]
    Other = 0,
    MannedSpacecraft = 1,
    Unmanned = 2,
    Booster = 3,
    Debris = 10,
    SatelliteUnknownUnspecifiedMission = 11,
    SatelliteCommunication = 12,
    SatelliteNavigation = 13,
    SatelliteScienceExperimentalDemonstration = 14,
    SatelliteInert = 15,
    SatelliteEarthObservation = 16,
    SatelliteSpaceSurveillance = 17,
    SatelliteAstronomy = 18,
}

impl PlatformSpaceCategory {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::MannedSpacecraft),
            2 => Some(Self::Unmanned),
            3 => Some(Self::Booster),
            10 => Some(Self::Debris),
            11 => Some(Self::SatelliteUnknownUnspecifiedMission),
            12 => Some(Self::SatelliteCommunication),
            13 => Some(Self::SatelliteNavigation),
            14 => Some(Self::SatelliteScienceExperimentalDemonstration),
            15 => Some(Self::SatelliteInert),
            16 => Some(Self::SatelliteEarthObservation),
            17 => Some(Self::SatelliteSpaceSurveillance),
            18 => Some(Self::SatelliteAstronomy),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::MannedSpacecraft => "Manned Spacecraft",
            Self::Unmanned => "Unmanned",
            Self::Booster => "Booster",
            Self::Debris => "Debris",
            Self::SatelliteUnknownUnspecifiedMission => "Satellite - Unknown/Unspecified Mission",
            Self::SatelliteCommunication => "Satellite - Communication",
            Self::SatelliteNavigation => "Satellite - Navigation",
            Self::SatelliteScienceExperimentalDemonstration => "Satellite - Science/Experimental/Demonstration",
            Self::SatelliteInert => "Satellite - Inert (Target/Reflector/Calibration)",
            Self::SatelliteEarthObservation => "Satellite - Earth Observation",
            Self::SatelliteSpaceSurveillance => "Satellite - Space Surveillance",
            Self::SatelliteAstronomy => "Satellite - Astronomy",
        }
    }
}


impl Marshal for PlatformSpaceCategory {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformSpaceCategory {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformSpaceCategory {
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
        let original = PlatformSpaceCategory::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformSpaceCategory::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformSpaceCategory::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformSpaceCategory::Other);
    }
}
