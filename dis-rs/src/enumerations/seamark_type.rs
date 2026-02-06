use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Seamark Type [UID 891] (SISO-REF-010 uid 891)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SeamarkType {
    #[default]
    Other = 0,
    ConicalBuoy = 1,
    CanBuoy = 2,
    SphericalBuoy = 3,
    PillarBuoy = 4,
    SparBuoy = 5,
    BarrelBuoy = 6,
    Superbuoy = 7,
    StakePolePost = 8,
    Perch = 9,
    Withy = 10,
    Beacon = 11,
    BeaconTower = 12,
    LatticeBeacon = 13,
    PileBeacon = 14,
    Cairn = 15,
    BuoyantBeacon = 16,
    FishingBuoy = 17,
}

impl SeamarkType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::ConicalBuoy),
            2 => Some(Self::CanBuoy),
            3 => Some(Self::SphericalBuoy),
            4 => Some(Self::PillarBuoy),
            5 => Some(Self::SparBuoy),
            6 => Some(Self::BarrelBuoy),
            7 => Some(Self::Superbuoy),
            8 => Some(Self::StakePolePost),
            9 => Some(Self::Perch),
            10 => Some(Self::Withy),
            11 => Some(Self::Beacon),
            12 => Some(Self::BeaconTower),
            13 => Some(Self::LatticeBeacon),
            14 => Some(Self::PileBeacon),
            15 => Some(Self::Cairn),
            16 => Some(Self::BuoyantBeacon),
            17 => Some(Self::FishingBuoy),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::ConicalBuoy => "Conical Buoy (Nun, Ogival)",
            Self::CanBuoy => "Can Buoy (Cylindrical)",
            Self::SphericalBuoy => "Spherical Buoy",
            Self::PillarBuoy => "Pillar Buoy",
            Self::SparBuoy => "Spar Buoy (Spindle)",
            Self::BarrelBuoy => "Barrel Buoy (Tun)",
            Self::Superbuoy => "Superbuoy",
            Self::StakePolePost => "Stake/Pole/Post",
            Self::Perch => "Perch",
            Self::Withy => "Withy",
            Self::Beacon => "Beacon",
            Self::BeaconTower => "Beacon Tower",
            Self::LatticeBeacon => "Lattice Beacon",
            Self::PileBeacon => "Pile Beacon",
            Self::Cairn => "Cairn",
            Self::BuoyantBeacon => "Buoyant Beacon",
            Self::FishingBuoy => "Fishing Buoy",
        }
    }
}


impl Marshal for SeamarkType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SeamarkType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for SeamarkType {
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
        let original = SeamarkType::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SeamarkType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SeamarkType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SeamarkType::Other);
    }
}
