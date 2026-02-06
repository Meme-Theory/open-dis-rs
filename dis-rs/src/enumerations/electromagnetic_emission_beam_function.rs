use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Electromagnetic Emission-Beam Function [UID 78] (SISO-REF-010 uid 78)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ElectromagneticEmissionBeamFunction {
    #[default]
    Other = 0,
    Search = 1,
    HeightFinding = 2,
    Acquisition = 3,
    Tracking = 4,
    AcquisitionAndTracking = 5,
    CommandGuidance = 6,
    Illumination = 7,
    Ranging = 8,
    MissileBeacon = 9,
    MissileFusing = 10,
    ActiveRadarMissileSeeker = 11,
    Jamming = 12,
    Iff = 13,
    NavigationWeather = 14,
    Meteorological = 15,
    DataTransmission = 16,
    NavigationalDirectionalBeacon = 17,
    GroundMapping = 19,
    TimeSharedSearch = 20,
    TimeSharedAcquisition = 21,
    TimeSharedTrack = 22,
    TimeSharedCommandGuidance = 23,
    TimeSharedIllumination = 24,
    TimeSharedJamming = 25,
}

impl ElectromagneticEmissionBeamFunction {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Search),
            2 => Some(Self::HeightFinding),
            3 => Some(Self::Acquisition),
            4 => Some(Self::Tracking),
            5 => Some(Self::AcquisitionAndTracking),
            6 => Some(Self::CommandGuidance),
            7 => Some(Self::Illumination),
            8 => Some(Self::Ranging),
            9 => Some(Self::MissileBeacon),
            10 => Some(Self::MissileFusing),
            11 => Some(Self::ActiveRadarMissileSeeker),
            12 => Some(Self::Jamming),
            13 => Some(Self::Iff),
            14 => Some(Self::NavigationWeather),
            15 => Some(Self::Meteorological),
            16 => Some(Self::DataTransmission),
            17 => Some(Self::NavigationalDirectionalBeacon),
            19 => Some(Self::GroundMapping),
            20 => Some(Self::TimeSharedSearch),
            21 => Some(Self::TimeSharedAcquisition),
            22 => Some(Self::TimeSharedTrack),
            23 => Some(Self::TimeSharedCommandGuidance),
            24 => Some(Self::TimeSharedIllumination),
            25 => Some(Self::TimeSharedJamming),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Search => "Search",
            Self::HeightFinding => "Height Finding",
            Self::Acquisition => "Acquisition",
            Self::Tracking => "Tracking",
            Self::AcquisitionAndTracking => "Acquisition and tracking",
            Self::CommandGuidance => "Command guidance",
            Self::Illumination => "Illumination",
            Self::Ranging => "Ranging",
            Self::MissileBeacon => "Missile beacon",
            Self::MissileFusing => "Missile Fusing",
            Self::ActiveRadarMissileSeeker => "Active radar missile seeker",
            Self::Jamming => "Jamming",
            Self::Iff => "IFF",
            Self::NavigationWeather => "Navigation / Weather",
            Self::Meteorological => "Meteorological",
            Self::DataTransmission => "Data transmission",
            Self::NavigationalDirectionalBeacon => "Navigational directional beacon",
            Self::GroundMapping => "Ground Mapping",
            Self::TimeSharedSearch => "Time-Shared Search",
            Self::TimeSharedAcquisition => "Time-Shared Acquisition",
            Self::TimeSharedTrack => "Time-Shared Track",
            Self::TimeSharedCommandGuidance => "Time-Shared Command Guidance",
            Self::TimeSharedIllumination => "Time-Shared Illumination",
            Self::TimeSharedJamming => "Time-Shared Jamming",
        }
    }
}


impl Marshal for ElectromagneticEmissionBeamFunction {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ElectromagneticEmissionBeamFunction {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for ElectromagneticEmissionBeamFunction {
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
        let original = ElectromagneticEmissionBeamFunction::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ElectromagneticEmissionBeamFunction::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ElectromagneticEmissionBeamFunction::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ElectromagneticEmissionBeamFunction::Other);
    }
}
