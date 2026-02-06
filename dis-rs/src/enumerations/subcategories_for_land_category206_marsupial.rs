use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Subcategories for Land Category 206 - Marsupial [UID 106] (SISO-REF-010 uid 106)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SubcategoriesForLandCategory206Marsupial {
    #[default]
    BrownFourEyedOpossum = 1,
    BushyTailedOpossum = 2,
    TatesShrewOpossum = 90,
    GreaterBilby = 100,
    TasmanianDevil = 110,
    BrushTailedRockWallaby = 150,
    EasternWallaroo = 160,
    RedKangaroo = 170,
    QueenslandKoala = 200,
    SouthernHairyNosedWombat = 205,
    BrushtailPossum = 210,
    SugarGlider = 211,
}

impl SubcategoriesForLandCategory206Marsupial {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::BrownFourEyedOpossum),
            2 => Some(Self::BushyTailedOpossum),
            90 => Some(Self::TatesShrewOpossum),
            100 => Some(Self::GreaterBilby),
            110 => Some(Self::TasmanianDevil),
            150 => Some(Self::BrushTailedRockWallaby),
            160 => Some(Self::EasternWallaroo),
            170 => Some(Self::RedKangaroo),
            200 => Some(Self::QueenslandKoala),
            205 => Some(Self::SouthernHairyNosedWombat),
            210 => Some(Self::BrushtailPossum),
            211 => Some(Self::SugarGlider),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::BrownFourEyedOpossum => "Brown Four-Eyed Opossum",
            Self::BushyTailedOpossum => "Bushy-Tailed Opossum",
            Self::TatesShrewOpossum => "Tate's Shrew Opossum",
            Self::GreaterBilby => "Greater Bilby",
            Self::TasmanianDevil => "Tasmanian Devil",
            Self::BrushTailedRockWallaby => "Brush-Tailed Rock-Wallaby",
            Self::EasternWallaroo => "Eastern Wallaroo",
            Self::RedKangaroo => "Red Kangaroo",
            Self::QueenslandKoala => "Queensland Koala",
            Self::SouthernHairyNosedWombat => "Southern Hairy-Nosed Wombat",
            Self::BrushtailPossum => "Brushtail Possum",
            Self::SugarGlider => "Sugar Glider",
        }
    }
}


impl Marshal for SubcategoriesForLandCategory206Marsupial {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SubcategoriesForLandCategory206Marsupial {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::BrownFourEyedOpossum))
    }
}

impl PduSize for SubcategoriesForLandCategory206Marsupial {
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
        let original = SubcategoriesForLandCategory206Marsupial::BrownFourEyedOpossum;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = SubcategoriesForLandCategory206Marsupial::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SubcategoriesForLandCategory206Marsupial::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SubcategoriesForLandCategory206Marsupial::BrownFourEyedOpossum);
    }
}
