use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Subcategories for Land Category 204 - Arachnid [UID 104] (SISO-REF-010 uid 104)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SubcategoriesForLandCategory204Arachnid {
    #[default]
    Spider = 1,
    Tick = 20,
    Scorpion = 30,
    Harvestmen = 40,
    Mite = 50,
}

impl SubcategoriesForLandCategory204Arachnid {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Spider),
            20 => Some(Self::Tick),
            30 => Some(Self::Scorpion),
            40 => Some(Self::Harvestmen),
            50 => Some(Self::Mite),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Spider => "Spider",
            Self::Tick => "Tick",
            Self::Scorpion => "Scorpion",
            Self::Harvestmen => "Harvestmen",
            Self::Mite => "Mite",
        }
    }
}


impl Marshal for SubcategoriesForLandCategory204Arachnid {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SubcategoriesForLandCategory204Arachnid {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Spider))
    }
}

impl PduSize for SubcategoriesForLandCategory204Arachnid {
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
        let original = SubcategoriesForLandCategory204Arachnid::Spider;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = SubcategoriesForLandCategory204Arachnid::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SubcategoriesForLandCategory204Arachnid::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SubcategoriesForLandCategory204Arachnid::Spider);
    }
}
