use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Land-Multiple Unit Utility Emergency Truck Subcategories [UID 433] (SISO-REF-010 uid 433)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformLandMultipleUnitUtilityEmergencyTruckSubcategories {
    #[default]
    Other = 0,
    FireEngineHookAndLadder = 1,
}

impl PlatformLandMultipleUnitUtilityEmergencyTruckSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::FireEngineHookAndLadder),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::FireEngineHookAndLadder => "Fire Engine, Hook And Ladder",
        }
    }
}


impl Marshal for PlatformLandMultipleUnitUtilityEmergencyTruckSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformLandMultipleUnitUtilityEmergencyTruckSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformLandMultipleUnitUtilityEmergencyTruckSubcategories {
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
        let original = PlatformLandMultipleUnitUtilityEmergencyTruckSubcategories::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformLandMultipleUnitUtilityEmergencyTruckSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformLandMultipleUnitUtilityEmergencyTruckSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformLandMultipleUnitUtilityEmergencyTruckSubcategories::Other);
    }
}
