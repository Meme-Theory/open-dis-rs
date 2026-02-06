use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Subcategories for Subsurface Category 201 - Mammal [UID 121] (SISO-REF-010 uid 121)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SubcategoriesForSubsurfaceCategory201Mammal {
    #[default]
    Whale = 1,
    BeakedWhale = 2,
    BelugaWhale = 3,
    BlueWhale = 4,
    BottlenoseWhale = 5,
    NorthernBottlenoseWhale = 6,
    SouthernBottlenoseWhale = 7,
    BowheadWhale = 8,
    BrydesWhale = 9,
    DwarfSpermWhale = 10,
    FinbackWhale = 11,
    GrayWhale = 12,
    HumpbackWhale = 13,
    LongFinnedPilotWhale = 14,
    MinkeWhale = 15,
    NorthernMinkeWhale = 16,
    SouthernMinkeWhale = 17,
    NarwhalWhale = 18,
    OrcaWhale = 19,
    PygmySpermWhale = 20,
    RightWhale = 21,
    NorthAtlanticRightWhale = 22,
    NorthPacificRightWhale = 23,
    SouthernRightWhale = 24,
    SeiWhale = 25,
    ShortFinnedPilotWhale = 26,
    SpermWhale = 27,
    Dolphin = 50,
    BottlenoseDolphin = 51,
    BottlenoseIndoPacificDolphin = 52,
    BottlenoseBurrunanDolphin = 53,
    AtlanticSpottedDolphin = 54,
    AustralianSnubfinDolphin = 55,
    ChileanBlackDolphin = 56,
    ChineseWhiteDolphin = 57,
    ClymeneDolphin = 58,
    Porpoise = 100,
    HarbourPorpoise = 101,
    CalifornianPorpoise = 102,
    DallsPorpoise = 103,
    BurmeistersPorpoise = 104,
    Seal = 120,
    BeardedSeal = 121,
    HarborSeal = 122,
    FurSeal = 123,
    WeddellSeal = 124,
    ElephantSeal = 125,
    SeaLion = 130,
    AustralianSeaLion = 131,
    CaliforniaSeaLion = 132,
    Walrus = 140,
    AtlanticWalrus = 141,
    PacificWalrus = 142,
    Otter = 150,
    SeaOtter = 151,
    Manatee = 160,
    FloridaManatee = 161,
    Dugongs = 162,
    PolarBear = 200,
}

impl SubcategoriesForSubsurfaceCategory201Mammal {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Whale),
            2 => Some(Self::BeakedWhale),
            3 => Some(Self::BelugaWhale),
            4 => Some(Self::BlueWhale),
            5 => Some(Self::BottlenoseWhale),
            6 => Some(Self::NorthernBottlenoseWhale),
            7 => Some(Self::SouthernBottlenoseWhale),
            8 => Some(Self::BowheadWhale),
            9 => Some(Self::BrydesWhale),
            10 => Some(Self::DwarfSpermWhale),
            11 => Some(Self::FinbackWhale),
            12 => Some(Self::GrayWhale),
            13 => Some(Self::HumpbackWhale),
            14 => Some(Self::LongFinnedPilotWhale),
            15 => Some(Self::MinkeWhale),
            16 => Some(Self::NorthernMinkeWhale),
            17 => Some(Self::SouthernMinkeWhale),
            18 => Some(Self::NarwhalWhale),
            19 => Some(Self::OrcaWhale),
            20 => Some(Self::PygmySpermWhale),
            21 => Some(Self::RightWhale),
            22 => Some(Self::NorthAtlanticRightWhale),
            23 => Some(Self::NorthPacificRightWhale),
            24 => Some(Self::SouthernRightWhale),
            25 => Some(Self::SeiWhale),
            26 => Some(Self::ShortFinnedPilotWhale),
            27 => Some(Self::SpermWhale),
            50 => Some(Self::Dolphin),
            51 => Some(Self::BottlenoseDolphin),
            52 => Some(Self::BottlenoseIndoPacificDolphin),
            53 => Some(Self::BottlenoseBurrunanDolphin),
            54 => Some(Self::AtlanticSpottedDolphin),
            55 => Some(Self::AustralianSnubfinDolphin),
            56 => Some(Self::ChileanBlackDolphin),
            57 => Some(Self::ChineseWhiteDolphin),
            58 => Some(Self::ClymeneDolphin),
            100 => Some(Self::Porpoise),
            101 => Some(Self::HarbourPorpoise),
            102 => Some(Self::CalifornianPorpoise),
            103 => Some(Self::DallsPorpoise),
            104 => Some(Self::BurmeistersPorpoise),
            120 => Some(Self::Seal),
            121 => Some(Self::BeardedSeal),
            122 => Some(Self::HarborSeal),
            123 => Some(Self::FurSeal),
            124 => Some(Self::WeddellSeal),
            125 => Some(Self::ElephantSeal),
            130 => Some(Self::SeaLion),
            131 => Some(Self::AustralianSeaLion),
            132 => Some(Self::CaliforniaSeaLion),
            140 => Some(Self::Walrus),
            141 => Some(Self::AtlanticWalrus),
            142 => Some(Self::PacificWalrus),
            150 => Some(Self::Otter),
            151 => Some(Self::SeaOtter),
            160 => Some(Self::Manatee),
            161 => Some(Self::FloridaManatee),
            162 => Some(Self::Dugongs),
            200 => Some(Self::PolarBear),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Whale => "Whale",
            Self::BeakedWhale => "Beaked Whale",
            Self::BelugaWhale => "Beluga Whale",
            Self::BlueWhale => "Blue Whale",
            Self::BottlenoseWhale => "Bottlenose Whale",
            Self::NorthernBottlenoseWhale => "Northern Bottlenose Whale",
            Self::SouthernBottlenoseWhale => "Southern Bottlenose Whale",
            Self::BowheadWhale => "Bowhead Whale",
            Self::BrydesWhale => "Bryde's Whale",
            Self::DwarfSpermWhale => "Dwarf Sperm Whale",
            Self::FinbackWhale => "Finback Whale",
            Self::GrayWhale => "Gray Whale",
            Self::HumpbackWhale => "Humpback Whale",
            Self::LongFinnedPilotWhale => "Long-Finned Pilot Whale",
            Self::MinkeWhale => "Minke Whale",
            Self::NorthernMinkeWhale => "Northern Minke Whale",
            Self::SouthernMinkeWhale => "Southern Minke Whale",
            Self::NarwhalWhale => "Narwhal Whale",
            Self::OrcaWhale => "Orca Whale",
            Self::PygmySpermWhale => "Pygmy Sperm Whale",
            Self::RightWhale => "Right Whale",
            Self::NorthAtlanticRightWhale => "North Atlantic Right Whale",
            Self::NorthPacificRightWhale => "North Pacific Right Whale",
            Self::SouthernRightWhale => "Southern Right Whale",
            Self::SeiWhale => "Sei Whale",
            Self::ShortFinnedPilotWhale => "Short-Finned Pilot Whale",
            Self::SpermWhale => "Sperm Whale",
            Self::Dolphin => "Dolphin",
            Self::BottlenoseDolphin => "Bottlenose Dolphin",
            Self::BottlenoseIndoPacificDolphin => "Bottlenose Indo-Pacific Dolphin",
            Self::BottlenoseBurrunanDolphin => "Bottlenose Burrunan Dolphin",
            Self::AtlanticSpottedDolphin => "Atlantic Spotted Dolphin",
            Self::AustralianSnubfinDolphin => "Australian Snubfin Dolphin",
            Self::ChileanBlackDolphin => "Chilean Black Dolphin",
            Self::ChineseWhiteDolphin => "Chinese White Dolphin",
            Self::ClymeneDolphin => "Clymene Dolphin",
            Self::Porpoise => "Porpoise",
            Self::HarbourPorpoise => "Harbour Porpoise",
            Self::CalifornianPorpoise => "Californian Porpoise",
            Self::DallsPorpoise => "Dall's Porpoise",
            Self::BurmeistersPorpoise => "Burmeister's Porpoise",
            Self::Seal => "Seal",
            Self::BeardedSeal => "Bearded Seal",
            Self::HarborSeal => "Harbor Seal",
            Self::FurSeal => "Fur Seal",
            Self::WeddellSeal => "Weddell Seal",
            Self::ElephantSeal => "Elephant Seal",
            Self::SeaLion => "Sea Lion",
            Self::AustralianSeaLion => "Australian Sea Lion",
            Self::CaliforniaSeaLion => "California Sea Lion",
            Self::Walrus => "Walrus",
            Self::AtlanticWalrus => "Atlantic Walrus",
            Self::PacificWalrus => "Pacific Walrus",
            Self::Otter => "Otter",
            Self::SeaOtter => "Sea Otter",
            Self::Manatee => "Manatee",
            Self::FloridaManatee => "Florida Manatee",
            Self::Dugongs => "Dugongs",
            Self::PolarBear => "Polar Bear",
        }
    }
}


impl Marshal for SubcategoriesForSubsurfaceCategory201Mammal {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SubcategoriesForSubsurfaceCategory201Mammal {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Whale))
    }
}

impl PduSize for SubcategoriesForSubsurfaceCategory201Mammal {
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
        let original = SubcategoriesForSubsurfaceCategory201Mammal::Whale;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = SubcategoriesForSubsurfaceCategory201Mammal::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SubcategoriesForSubsurfaceCategory201Mammal::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SubcategoriesForSubsurfaceCategory201Mammal::Whale);
    }
}
