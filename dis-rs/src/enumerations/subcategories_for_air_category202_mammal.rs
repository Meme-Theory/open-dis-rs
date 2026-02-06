use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Subcategories for Air Category 202 - Mammal [UID 112] (SISO-REF-010 uid 112)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SubcategoriesForAirCategory202Mammal {
    #[default]
    Bat = 1,
    FlyingSquirrel = 10,
    GlidingPossum = 20,
}

impl SubcategoriesForAirCategory202Mammal {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Bat),
            10 => Some(Self::FlyingSquirrel),
            20 => Some(Self::GlidingPossum),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Bat => "Bat",
            Self::FlyingSquirrel => "Flying Squirrel",
            Self::GlidingPossum => "Gliding Possum",
        }
    }
}


impl Marshal for SubcategoriesForAirCategory202Mammal {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SubcategoriesForAirCategory202Mammal {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Bat))
    }
}

impl PduSize for SubcategoriesForAirCategory202Mammal {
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
        let original = SubcategoriesForAirCategory202Mammal::Bat;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = SubcategoriesForAirCategory202Mammal::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SubcategoriesForAirCategory202Mammal::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SubcategoriesForAirCategory202Mammal::Bat);
    }
}
