use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Subcategories for Subsurface Category 200 - Fish [UID 120] (SISO-REF-010 uid 120)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SubcategoriesForSubsurfaceCategory200Fish {
    #[default]
    ForageFishSmallSchooling = 1,
    Herring = 2,
    Sardines = 3,
    Krill = 4,
    Squid = 5,
    MediumSchoolingFish = 30,
    Hake = 31,
    Cod = 32,
    Haddock = 33,
    Mackerel = 34,
    LargeSchoolingFish = 60,
    Tuna = 61,
    SmallShark = 90,
    DogfishShark = 91,
    MediumShark = 120,
    MakoShark = 121,
    HammerheadShark = 122,
    LargeShark = 150,
    GreatWhiteShark = 151,
    TigerShark = 152,
    BlueShark = 153,
    WhaleShark = 154,
    Skate = 180,
    Stingray = 181,
    Eel = 190,
    Marlin = 200,
    Swordfish = 201,
}

impl SubcategoriesForSubsurfaceCategory200Fish {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::ForageFishSmallSchooling),
            2 => Some(Self::Herring),
            3 => Some(Self::Sardines),
            4 => Some(Self::Krill),
            5 => Some(Self::Squid),
            30 => Some(Self::MediumSchoolingFish),
            31 => Some(Self::Hake),
            32 => Some(Self::Cod),
            33 => Some(Self::Haddock),
            34 => Some(Self::Mackerel),
            60 => Some(Self::LargeSchoolingFish),
            61 => Some(Self::Tuna),
            90 => Some(Self::SmallShark),
            91 => Some(Self::DogfishShark),
            120 => Some(Self::MediumShark),
            121 => Some(Self::MakoShark),
            122 => Some(Self::HammerheadShark),
            150 => Some(Self::LargeShark),
            151 => Some(Self::GreatWhiteShark),
            152 => Some(Self::TigerShark),
            153 => Some(Self::BlueShark),
            154 => Some(Self::WhaleShark),
            180 => Some(Self::Skate),
            181 => Some(Self::Stingray),
            190 => Some(Self::Eel),
            200 => Some(Self::Marlin),
            201 => Some(Self::Swordfish),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::ForageFishSmallSchooling => "Forage Fish, Small Schooling",
            Self::Herring => "Herring",
            Self::Sardines => "Sardines",
            Self::Krill => "Krill",
            Self::Squid => "Squid",
            Self::MediumSchoolingFish => "Medium Schooling Fish",
            Self::Hake => "Hake",
            Self::Cod => "Cod",
            Self::Haddock => "Haddock",
            Self::Mackerel => "Mackerel",
            Self::LargeSchoolingFish => "Large Schooling Fish",
            Self::Tuna => "Tuna",
            Self::SmallShark => "Small Shark",
            Self::DogfishShark => "Dogfish Shark",
            Self::MediumShark => "Medium Shark",
            Self::MakoShark => "Mako Shark",
            Self::HammerheadShark => "Hammerhead Shark",
            Self::LargeShark => "Large Shark",
            Self::GreatWhiteShark => "Great White Shark",
            Self::TigerShark => "Tiger Shark",
            Self::BlueShark => "Blue Shark",
            Self::WhaleShark => "Whale Shark",
            Self::Skate => "Skate",
            Self::Stingray => "Stingray",
            Self::Eel => "Eel",
            Self::Marlin => "Marlin",
            Self::Swordfish => "Swordfish",
        }
    }
}


impl Marshal for SubcategoriesForSubsurfaceCategory200Fish {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SubcategoriesForSubsurfaceCategory200Fish {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::ForageFishSmallSchooling))
    }
}

impl PduSize for SubcategoriesForSubsurfaceCategory200Fish {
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
        let original = SubcategoriesForSubsurfaceCategory200Fish::ForageFishSmallSchooling;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = SubcategoriesForSubsurfaceCategory200Fish::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SubcategoriesForSubsurfaceCategory200Fish::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SubcategoriesForSubsurfaceCategory200Fish::ForageFishSmallSchooling);
    }
}
