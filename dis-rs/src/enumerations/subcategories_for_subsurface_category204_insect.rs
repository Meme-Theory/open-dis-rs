use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Subcategories for Subsurface Category 204 - Insect [UID 124] (SISO-REF-010 uid 124)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SubcategoriesForSubsurfaceCategory204Insect {
    #[default]
    SeaSkater = 1,
    WaterBeetle = 2,
}

impl SubcategoriesForSubsurfaceCategory204Insect {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::SeaSkater),
            2 => Some(Self::WaterBeetle),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SeaSkater => "Sea Skater",
            Self::WaterBeetle => "Water Beetle",
        }
    }
}


impl Marshal for SubcategoriesForSubsurfaceCategory204Insect {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SubcategoriesForSubsurfaceCategory204Insect {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::SeaSkater))
    }
}

impl PduSize for SubcategoriesForSubsurfaceCategory204Insect {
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
        let original = SubcategoriesForSubsurfaceCategory204Insect::SeaSkater;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = SubcategoriesForSubsurfaceCategory204Insect::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SubcategoriesForSubsurfaceCategory204Insect::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SubcategoriesForSubsurfaceCategory204Insect::SeaSkater);
    }
}
