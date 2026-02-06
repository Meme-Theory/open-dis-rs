use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Class 9 Supply Category - Repair Parts and Components [UID 609] (SISO-REF-010 uid 609)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Class9SupplyCategory {
    #[default]
    Other = 1,
    AAir = 2,
    BGroundSupportMateriel = 3,
    DAdminVehicles = 4,
    GElectronics = 5,
    KTacticalVehicles = 6,
    LMissiles = 7,
    MWeapons = 8,
    NSpecialWeapons = 9,
    XAircraftEngines = 10,
}

impl Class9SupplyCategory {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Other),
            2 => Some(Self::AAir),
            3 => Some(Self::BGroundSupportMateriel),
            4 => Some(Self::DAdminVehicles),
            5 => Some(Self::GElectronics),
            6 => Some(Self::KTacticalVehicles),
            7 => Some(Self::LMissiles),
            8 => Some(Self::MWeapons),
            9 => Some(Self::NSpecialWeapons),
            10 => Some(Self::XAircraftEngines),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::AAir => "A - Air",
            Self::BGroundSupportMateriel => "B - Ground Support Materiel",
            Self::DAdminVehicles => "D - Admin Vehicles",
            Self::GElectronics => "G - Electronics",
            Self::KTacticalVehicles => "K - Tactical Vehicles",
            Self::LMissiles => "L - Missiles",
            Self::MWeapons => "M - Weapons",
            Self::NSpecialWeapons => "N - Special Weapons",
            Self::XAircraftEngines => "X - Aircraft Engines",
        }
    }
}


impl Marshal for Class9SupplyCategory {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Class9SupplyCategory {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for Class9SupplyCategory {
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
        let original = Class9SupplyCategory::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = Class9SupplyCategory::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Class9SupplyCategory::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Class9SupplyCategory::Other);
    }
}
