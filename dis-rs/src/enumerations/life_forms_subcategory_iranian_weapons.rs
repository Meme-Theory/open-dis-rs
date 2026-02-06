use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Forms-Subcategory-Iranian Weapons [UID 471] (SISO-REF-010 uid 471)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormsSubcategoryIranianWeapons {
    #[default]
    Misagh2 = 1,
    Rbs70 = 2,
}

impl LifeFormsSubcategoryIranianWeapons {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Misagh2),
            2 => Some(Self::Rbs70),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Misagh2 => "Misagh-2",
            Self::Rbs70 => "RBS-70",
        }
    }
}


impl Marshal for LifeFormsSubcategoryIranianWeapons {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormsSubcategoryIranianWeapons {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Misagh2))
    }
}

impl PduSize for LifeFormsSubcategoryIranianWeapons {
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
        let original = LifeFormsSubcategoryIranianWeapons::Misagh2;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = LifeFormsSubcategoryIranianWeapons::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormsSubcategoryIranianWeapons::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormsSubcategoryIranianWeapons::Misagh2);
    }
}
