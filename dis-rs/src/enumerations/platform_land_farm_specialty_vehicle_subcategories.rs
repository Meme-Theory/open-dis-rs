use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Land-Farm Specialty Vehicle Subcategories [UID 435] (SISO-REF-010 uid 435)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformLandFarmSpecialtyVehicleSubcategories {
    #[default]
    Other = 0,
    Tractor = 1,
    HarvesterReaper = 2,
    Skidder = 3,
    Forwarder = 4,
    LawnMowerOther = 5,
    LawnMowerRiding = 6,
    LawnMowerStanding = 7,
    LawnMowerPush = 8,
}

impl PlatformLandFarmSpecialtyVehicleSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Tractor),
            2 => Some(Self::HarvesterReaper),
            3 => Some(Self::Skidder),
            4 => Some(Self::Forwarder),
            5 => Some(Self::LawnMowerOther),
            6 => Some(Self::LawnMowerRiding),
            7 => Some(Self::LawnMowerStanding),
            8 => Some(Self::LawnMowerPush),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Tractor => "Tractor",
            Self::HarvesterReaper => "Harvester/Reaper",
            Self::Skidder => "Skidder",
            Self::Forwarder => "Forwarder",
            Self::LawnMowerOther => "Lawn Mower, Other",
            Self::LawnMowerRiding => "Lawn Mower, Riding",
            Self::LawnMowerStanding => "Lawn Mower, Standing",
            Self::LawnMowerPush => "Lawn Mower, Push",
        }
    }
}


impl Marshal for PlatformLandFarmSpecialtyVehicleSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformLandFarmSpecialtyVehicleSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformLandFarmSpecialtyVehicleSubcategories {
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
        let original = PlatformLandFarmSpecialtyVehicleSubcategories::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformLandFarmSpecialtyVehicleSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformLandFarmSpecialtyVehicleSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformLandFarmSpecialtyVehicleSubcategories::Other);
    }
}
