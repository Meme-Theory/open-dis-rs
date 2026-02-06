use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Class 2 Supply Category - Clothing, Individual Equipment, Tools, Admin. Supplies [UID 602] (SISO-REF-010 uid 602)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Class2SupplyCategory {
    #[default]
    Other = 1,
    AAir = 2,
    BGroundSupportMateriel = 3,
    EGeneralSupplies = 4,
    FClothing = 5,
    GElectronics = 6,
    MWeapons = 7,
    TIndustrialSupplies = 8,
}

impl Class2SupplyCategory {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Other),
            2 => Some(Self::AAir),
            3 => Some(Self::BGroundSupportMateriel),
            4 => Some(Self::EGeneralSupplies),
            5 => Some(Self::FClothing),
            6 => Some(Self::GElectronics),
            7 => Some(Self::MWeapons),
            8 => Some(Self::TIndustrialSupplies),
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
            Self::EGeneralSupplies => "E - General Supplies",
            Self::FClothing => "F - Clothing",
            Self::GElectronics => "G - Electronics",
            Self::MWeapons => "M - Weapons (Humans)",
            Self::TIndustrialSupplies => "T - Industrial Supplies",
        }
    }
}


impl Marshal for Class2SupplyCategory {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Class2SupplyCategory {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for Class2SupplyCategory {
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
        let original = Class2SupplyCategory::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = Class2SupplyCategory::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Class2SupplyCategory::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Class2SupplyCategory::Other);
    }
}
