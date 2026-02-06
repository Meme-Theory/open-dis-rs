use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Variants for Land Categories Reptiles, Amphibians, Insects, and Arachnids [UID 135] (SISO-REF-010 uid 135)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum VariantsForLandCategoriesReptilesAmphibiansInsectsAndArachnids {
    #[default]
    Black = 1,
    Green = 2,
    Spotted = 3,
    Red = 4,
    Brown = 5,
}

impl VariantsForLandCategoriesReptilesAmphibiansInsectsAndArachnids {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Black),
            2 => Some(Self::Green),
            3 => Some(Self::Spotted),
            4 => Some(Self::Red),
            5 => Some(Self::Brown),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Black => "Black",
            Self::Green => "Green",
            Self::Spotted => "Spotted",
            Self::Red => "Red",
            Self::Brown => "Brown",
        }
    }
}


impl Marshal for VariantsForLandCategoriesReptilesAmphibiansInsectsAndArachnids {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for VariantsForLandCategoriesReptilesAmphibiansInsectsAndArachnids {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Black))
    }
}

impl PduSize for VariantsForLandCategoriesReptilesAmphibiansInsectsAndArachnids {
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
        let original = VariantsForLandCategoriesReptilesAmphibiansInsectsAndArachnids::Black;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = VariantsForLandCategoriesReptilesAmphibiansInsectsAndArachnids::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = VariantsForLandCategoriesReptilesAmphibiansInsectsAndArachnids::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, VariantsForLandCategoriesReptilesAmphibiansInsectsAndArachnids::Black);
    }
}
