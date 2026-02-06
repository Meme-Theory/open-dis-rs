use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Subcategories for Land Category 200 - Mammal [UID 100] (SISO-REF-010 uid 100)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SubcategoriesForLandCategory200Mammal {
    #[default]
    SmallDog = 1,
    Chihuahua = 2,
    MediumDog = 10,
    AustralianCattleDog = 11,
    LargeDog = 20,
    GermanShepherd = 21,
    VeryLargeDog = 30,
    GiantTurkishKangal = 31,
    Sheep = 40,
    Goat = 41,
    Pig = 50,
    Cow = 60,
    Ox = 61,
    OxWithCart = 70,
    Horse = 80,
    Donkey = 81,
    Mule = 82,
    HorseWithRider = 90,
    HorseWithCargo = 91,
    DonkeyWithRider = 92,
    DonkeyWithCargo = 93,
    MuleWithRider = 94,
    MuleWithCargo = 95,
    Camel = 100,
    DromedaryCamel = 101,
    BactrianCamel = 102,
    DromedaryCamelWithRider = 110,
    DromedaryCamelWithCargo = 111,
    Rat = 200,
}

impl SubcategoriesForLandCategory200Mammal {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::SmallDog),
            2 => Some(Self::Chihuahua),
            10 => Some(Self::MediumDog),
            11 => Some(Self::AustralianCattleDog),
            20 => Some(Self::LargeDog),
            21 => Some(Self::GermanShepherd),
            30 => Some(Self::VeryLargeDog),
            31 => Some(Self::GiantTurkishKangal),
            40 => Some(Self::Sheep),
            41 => Some(Self::Goat),
            50 => Some(Self::Pig),
            60 => Some(Self::Cow),
            61 => Some(Self::Ox),
            70 => Some(Self::OxWithCart),
            80 => Some(Self::Horse),
            81 => Some(Self::Donkey),
            82 => Some(Self::Mule),
            90 => Some(Self::HorseWithRider),
            91 => Some(Self::HorseWithCargo),
            92 => Some(Self::DonkeyWithRider),
            93 => Some(Self::DonkeyWithCargo),
            94 => Some(Self::MuleWithRider),
            95 => Some(Self::MuleWithCargo),
            100 => Some(Self::Camel),
            101 => Some(Self::DromedaryCamel),
            102 => Some(Self::BactrianCamel),
            110 => Some(Self::DromedaryCamelWithRider),
            111 => Some(Self::DromedaryCamelWithCargo),
            200 => Some(Self::Rat),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SmallDog => "Small Dog",
            Self::Chihuahua => "Chihuahua",
            Self::MediumDog => "Medium Dog",
            Self::AustralianCattleDog => "Australian Cattle Dog",
            Self::LargeDog => "Large Dog",
            Self::GermanShepherd => "German Shepherd",
            Self::VeryLargeDog => "Very Large Dog",
            Self::GiantTurkishKangal => "Giant Turkish Kangal",
            Self::Sheep => "Sheep",
            Self::Goat => "Goat",
            Self::Pig => "Pig",
            Self::Cow => "Cow",
            Self::Ox => "Ox",
            Self::OxWithCart => "Ox With Cart",
            Self::Horse => "Horse",
            Self::Donkey => "Donkey",
            Self::Mule => "Mule",
            Self::HorseWithRider => "Horse With Rider",
            Self::HorseWithCargo => "Horse With Cargo",
            Self::DonkeyWithRider => "Donkey With Rider",
            Self::DonkeyWithCargo => "Donkey With Cargo",
            Self::MuleWithRider => "Mule With Rider",
            Self::MuleWithCargo => "Mule With Cargo",
            Self::Camel => "Camel",
            Self::DromedaryCamel => "Dromedary Camel (One Hump)",
            Self::BactrianCamel => "Bactrian Camel (Two Humps)",
            Self::DromedaryCamelWithRider => "Dromedary Camel With Rider",
            Self::DromedaryCamelWithCargo => "Dromedary Camel With Cargo",
            Self::Rat => "Rat",
        }
    }
}


impl Marshal for SubcategoriesForLandCategory200Mammal {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SubcategoriesForLandCategory200Mammal {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::SmallDog))
    }
}

impl PduSize for SubcategoriesForLandCategory200Mammal {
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
        let original = SubcategoriesForLandCategory200Mammal::SmallDog;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = SubcategoriesForLandCategory200Mammal::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SubcategoriesForLandCategory200Mammal::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SubcategoriesForLandCategory200Mammal::SmallDog);
    }
}
