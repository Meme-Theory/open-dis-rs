use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Class 11 Supply Category - Supplies (Non Doctrinal) [UID 611] (SISO-REF-010 uid 611)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Class11SupplyCategorySupplies {
    #[default]
    Other = 1,
    Pallets = 2,
    FuelTanksDrumsAndBladders = 3,
    Chests = 4,
    Boxes = 5,
}

impl Class11SupplyCategorySupplies {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Other),
            2 => Some(Self::Pallets),
            3 => Some(Self::FuelTanksDrumsAndBladders),
            4 => Some(Self::Chests),
            5 => Some(Self::Boxes),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Pallets => "Pallets",
            Self::FuelTanksDrumsAndBladders => "Fuel Tanks, Drums and Bladders",
            Self::Chests => "Chests",
            Self::Boxes => "Boxes",
        }
    }
}


impl Marshal for Class11SupplyCategorySupplies {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Class11SupplyCategorySupplies {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for Class11SupplyCategorySupplies {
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
        let original = Class11SupplyCategorySupplies::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = Class11SupplyCategorySupplies::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Class11SupplyCategorySupplies::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Class11SupplyCategorySupplies::Other);
    }
}
