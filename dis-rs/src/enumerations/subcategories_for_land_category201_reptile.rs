use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Subcategories for Land Category 201 - Reptile [UID 101] (SISO-REF-010 uid 101)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SubcategoriesForLandCategory201Reptile {
    #[default]
    NewZealandNorthernTuatara = 1,
    Monitor = 3,
    Gecko = 8,
    Iguana = 13,
    Chameleon = 17,
    NonVenomousSnake = 30,
    Boa = 31,
    Python = 35,
    Bullsnake = 39,
    Kingsnake = 43,
    VenomousSnake = 60,
    Rattlesnake = 61,
    Copperhead = 62,
    Cottonmouth = 63,
    Taipan = 64,
    Viper = 65,
    Cobra = 66,
    AustralianBrownSnake = 67,
    Tortoise = 90,
    Turtle = 100,
    AmericanAlligator = 120,
    Crocodile = 121,
    AustralianFreshwaterCrocodile = 122,
}

impl SubcategoriesForLandCategory201Reptile {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::NewZealandNorthernTuatara),
            3 => Some(Self::Monitor),
            8 => Some(Self::Gecko),
            13 => Some(Self::Iguana),
            17 => Some(Self::Chameleon),
            30 => Some(Self::NonVenomousSnake),
            31 => Some(Self::Boa),
            35 => Some(Self::Python),
            39 => Some(Self::Bullsnake),
            43 => Some(Self::Kingsnake),
            60 => Some(Self::VenomousSnake),
            61 => Some(Self::Rattlesnake),
            62 => Some(Self::Copperhead),
            63 => Some(Self::Cottonmouth),
            64 => Some(Self::Taipan),
            65 => Some(Self::Viper),
            66 => Some(Self::Cobra),
            67 => Some(Self::AustralianBrownSnake),
            90 => Some(Self::Tortoise),
            100 => Some(Self::Turtle),
            120 => Some(Self::AmericanAlligator),
            121 => Some(Self::Crocodile),
            122 => Some(Self::AustralianFreshwaterCrocodile),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NewZealandNorthernTuatara => "New Zealand Northern Tuatara",
            Self::Monitor => "Monitor",
            Self::Gecko => "Gecko",
            Self::Iguana => "Iguana",
            Self::Chameleon => "Chameleon",
            Self::NonVenomousSnake => "Non-Venomous Snake",
            Self::Boa => "Boa",
            Self::Python => "Python",
            Self::Bullsnake => "Bullsnake",
            Self::Kingsnake => "Kingsnake",
            Self::VenomousSnake => "Venomous Snake",
            Self::Rattlesnake => "Rattlesnake",
            Self::Copperhead => "Copperhead",
            Self::Cottonmouth => "Cottonmouth",
            Self::Taipan => "Taipan",
            Self::Viper => "Viper",
            Self::Cobra => "Cobra",
            Self::AustralianBrownSnake => "Australian Brown Snake",
            Self::Tortoise => "Tortoise",
            Self::Turtle => "Turtle",
            Self::AmericanAlligator => "American Alligator",
            Self::Crocodile => "Crocodile",
            Self::AustralianFreshwaterCrocodile => "Australian Freshwater Crocodile",
        }
    }
}


impl Marshal for SubcategoriesForLandCategory201Reptile {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SubcategoriesForLandCategory201Reptile {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NewZealandNorthernTuatara))
    }
}

impl PduSize for SubcategoriesForLandCategory201Reptile {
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
        let original = SubcategoriesForLandCategory201Reptile::NewZealandNorthernTuatara;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = SubcategoriesForLandCategory201Reptile::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SubcategoriesForLandCategory201Reptile::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SubcategoriesForLandCategory201Reptile::NewZealandNorthernTuatara);
    }
}
