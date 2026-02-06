use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Subcategories for Subsurface Category 203 - Crustacean [UID 123] (SISO-REF-010 uid 123)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SubcategoriesForSubsurfaceCategory203 {
    #[default]
    Shrimp = 1,
    SnappingShrimp = 2,
    Crayfish = 10,
    Lobster = 20,
    Crab = 30,
}

impl SubcategoriesForSubsurfaceCategory203 {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Shrimp),
            2 => Some(Self::SnappingShrimp),
            10 => Some(Self::Crayfish),
            20 => Some(Self::Lobster),
            30 => Some(Self::Crab),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Shrimp => "Shrimp",
            Self::SnappingShrimp => "Snapping Shrimp",
            Self::Crayfish => "Crayfish",
            Self::Lobster => "Lobster",
            Self::Crab => "Crab",
        }
    }
}


impl Marshal for SubcategoriesForSubsurfaceCategory203 {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SubcategoriesForSubsurfaceCategory203 {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Shrimp))
    }
}

impl PduSize for SubcategoriesForSubsurfaceCategory203 {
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
        let original = SubcategoriesForSubsurfaceCategory203::Shrimp;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = SubcategoriesForSubsurfaceCategory203::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SubcategoriesForSubsurfaceCategory203::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SubcategoriesForSubsurfaceCategory203::Shrimp);
    }
}
