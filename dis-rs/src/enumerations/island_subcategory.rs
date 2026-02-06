use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Island Subcategory [UID 715] (SISO-REF-010 uid 715)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IslandSubcategory {
    #[default]
    Other = 0,
    Islands10002499Km2 = 1,
    Islands25004999Km2 = 2,
    Islands50009999Km2 = 3,
    Islands1000024999Km2 = 4,
    Islands2500099999Km2 = 5,
    Islands100000Km2 = 6,
}

impl IslandSubcategory {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Islands10002499Km2),
            2 => Some(Self::Islands25004999Km2),
            3 => Some(Self::Islands50009999Km2),
            4 => Some(Self::Islands1000024999Km2),
            5 => Some(Self::Islands2500099999Km2),
            6 => Some(Self::Islands100000Km2),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Islands10002499Km2 => "Islands 1,000-2,499 km2 (386-965 sq mi)",
            Self::Islands25004999Km2 => "Islands 2,500-4,999 km2 (965-1,930 sq mi)",
            Self::Islands50009999Km2 => "Islands 5,000-9,999 km2 (1,931-3,861 sq mi)",
            Self::Islands1000024999Km2 => "Islands 10,000-24,999 km2 (3,861-9,652 sq mi)",
            Self::Islands2500099999Km2 => "Islands 25,000-99,999 km2 (9,653-38,610 sq mi)",
            Self::Islands100000Km2 => "Islands 100,000 km2 (39,000 sq mi) and Greater",
        }
    }
}


impl Marshal for IslandSubcategory {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IslandSubcategory {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for IslandSubcategory {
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
        let original = IslandSubcategory::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IslandSubcategory::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IslandSubcategory::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IslandSubcategory::Other);
    }
}
