use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Surface-Dry Cargo Ship Subcategories [UID 442] (SISO-REF-010 uid 442)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformSurfaceDryCargoShipSubcategories {
    #[default]
    CommonDryCargoShip = 1,
    DryBulkCargoShip = 2,
    ContainerShip = 3,
    ReeferShip = 4,
    RoRoShip = 5,
    Barge = 6,
    HeavyLiftShip = 7,
}

impl PlatformSurfaceDryCargoShipSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::CommonDryCargoShip),
            2 => Some(Self::DryBulkCargoShip),
            3 => Some(Self::ContainerShip),
            4 => Some(Self::ReeferShip),
            5 => Some(Self::RoRoShip),
            6 => Some(Self::Barge),
            7 => Some(Self::HeavyLiftShip),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::CommonDryCargoShip => "Common Dry Cargo Ship",
            Self::DryBulkCargoShip => "Dry Bulk Cargo Ship",
            Self::ContainerShip => "Container Ship",
            Self::ReeferShip => "Reefer Ship (Refrigerator Ship)",
            Self::RoRoShip => "Ro-Ro Ship (Roll-on/Roll-off Ship)",
            Self::Barge => "Barge",
            Self::HeavyLiftShip => "Heavy Lift Ship",
        }
    }
}


impl Marshal for PlatformSurfaceDryCargoShipSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformSurfaceDryCargoShipSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::CommonDryCargoShip))
    }
}

impl PduSize for PlatformSurfaceDryCargoShipSubcategories {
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
        let original = PlatformSurfaceDryCargoShipSubcategories::CommonDryCargoShip;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = PlatformSurfaceDryCargoShipSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformSurfaceDryCargoShipSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformSurfaceDryCargoShipSubcategories::CommonDryCargoShip);
    }
}
