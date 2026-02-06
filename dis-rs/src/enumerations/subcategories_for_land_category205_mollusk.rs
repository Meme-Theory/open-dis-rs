use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Subcategories for Land Category 205 - Mollusk [UID 105] (SISO-REF-010 uid 105)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SubcategoriesForLandCategory205Mollusk {
    #[default]
    Snail = 1,
    Slug = 50,
}

impl SubcategoriesForLandCategory205Mollusk {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Snail),
            50 => Some(Self::Slug),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Snail => "Snail",
            Self::Slug => "Slug",
        }
    }
}


impl Marshal for SubcategoriesForLandCategory205Mollusk {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SubcategoriesForLandCategory205Mollusk {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Snail))
    }
}

impl PduSize for SubcategoriesForLandCategory205Mollusk {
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
        let original = SubcategoriesForLandCategory205Mollusk::Snail;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = SubcategoriesForLandCategory205Mollusk::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SubcategoriesForLandCategory205Mollusk::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SubcategoriesForLandCategory205Mollusk::Snail);
    }
}
