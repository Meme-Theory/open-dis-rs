use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Land-Utility Emergency Car Subcategories [UID 440] (SISO-REF-010 uid 440)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformLandUtilityEmergencyCarSubcategories {
    #[default]
    Other = 0,
    AmbulanceCar = 1,
    PoliceCar = 2,
    PoliceChief = 3,
    Hearse = 4,
    Taxi = 5,
}

impl PlatformLandUtilityEmergencyCarSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::AmbulanceCar),
            2 => Some(Self::PoliceCar),
            3 => Some(Self::PoliceChief),
            4 => Some(Self::Hearse),
            5 => Some(Self::Taxi),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::AmbulanceCar => "Ambulance Car",
            Self::PoliceCar => "Police Car",
            Self::PoliceChief => "Police Chief",
            Self::Hearse => "Hearse",
            Self::Taxi => "Taxi",
        }
    }
}


impl Marshal for PlatformLandUtilityEmergencyCarSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformLandUtilityEmergencyCarSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformLandUtilityEmergencyCarSubcategories {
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
        let original = PlatformLandUtilityEmergencyCarSubcategories::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformLandUtilityEmergencyCarSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformLandUtilityEmergencyCarSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformLandUtilityEmergencyCarSubcategories::Other);
    }
}
