use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Subcategories for Land Category 202 - Amphibian [UID 102] (SISO-REF-010 uid 102)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SubcategoriesForLandCategory202Amphibian {
    #[default]
    Frog = 1,
    Toad = 2,
    Salamander = 170,
    Caecilian = 230,
}

impl SubcategoriesForLandCategory202Amphibian {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Frog),
            2 => Some(Self::Toad),
            170 => Some(Self::Salamander),
            230 => Some(Self::Caecilian),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Frog => "Frog",
            Self::Toad => "Toad",
            Self::Salamander => "Salamander",
            Self::Caecilian => "Caecilian",
        }
    }
}


impl Marshal for SubcategoriesForLandCategory202Amphibian {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SubcategoriesForLandCategory202Amphibian {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Frog))
    }
}

impl PduSize for SubcategoriesForLandCategory202Amphibian {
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
        let original = SubcategoriesForLandCategory202Amphibian::Frog;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = SubcategoriesForLandCategory202Amphibian::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SubcategoriesForLandCategory202Amphibian::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SubcategoriesForLandCategory202Amphibian::Frog);
    }
}
