use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Land-Car Subcategories [UID 428] (SISO-REF-010 uid 428)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformLandCarSubcategories {
    #[default]
    Other = 0,
    Generic = 10,
    GenericMiniMicrocar = 11,
    GenericEconomyCompact = 12,
    GenericIntermediateStandard = 13,
    GenericFullPremiumLuxury = 14,
    GenericOversize = 15,
    _2Door = 20,
    _2DoorCoupeMiniMicrocar = 21,
    _2DoorCoupeEconomyCompact = 22,
    _2DoorCoupeIntermediateStandard = 23,
    _3DoorHatchback = 30,
    _3DoorHatchbackMiniMicrocar = 31,
    _3DoorHatchbackEconomyCompact = 32,
    _4DoorSedan = 40,
    _4DoorSedanMiniMicrocar = 41,
    _4DoorSedanEconomyCompact = 42,
    _4DoorSedanIntermediateStandard = 43,
    _4DoorSedanFullPremiumLuxury = 44,
    _4DoorSedanOversize = 45,
    _5DoorHatchback = 50,
    _5DoorHatchbackMiniMicrocar = 51,
    _5DoorHatchbackEconomyCompact = 52,
    _5DoorHatchbackIntermediateStandard = 53,
    _5DoorHatchbackFullPremiumLuxury = 54,
    Wagon = 60,
    WagonEconomyCompact = 62,
    WagonIntermediateStandard = 63,
    WagonFullPremiumLuxury = 64,
    Minivan = 70,
    Limousine = 80,
    LimousineFullPremiumLuxury = 84,
    LimousineOversize = 85,
    Sports = 90,
    Convertible = 100,
    ConvertibleMiniMicrocar = 101,
    ConvertibleEconomyCompact = 102,
    ConvertibleIntermediateStandard = 103,
    ConvertibleFullPremiumLuxury = 104,
    SportsUtilityVehicle = 110,
    SportsUtilityVehicleSuvEconomyCompact = 112,
    SportsUtilityVehicleSuvIntermediateStandard = 113,
    SportsUtilityVehicleSuvFullPremiumLuxury = 114,
    SportsUtilityVehicle2 = 115,
}

impl PlatformLandCarSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            10 => Some(Self::Generic),
            11 => Some(Self::GenericMiniMicrocar),
            12 => Some(Self::GenericEconomyCompact),
            13 => Some(Self::GenericIntermediateStandard),
            14 => Some(Self::GenericFullPremiumLuxury),
            15 => Some(Self::GenericOversize),
            20 => Some(Self::_2Door),
            21 => Some(Self::_2DoorCoupeMiniMicrocar),
            22 => Some(Self::_2DoorCoupeEconomyCompact),
            23 => Some(Self::_2DoorCoupeIntermediateStandard),
            30 => Some(Self::_3DoorHatchback),
            31 => Some(Self::_3DoorHatchbackMiniMicrocar),
            32 => Some(Self::_3DoorHatchbackEconomyCompact),
            40 => Some(Self::_4DoorSedan),
            41 => Some(Self::_4DoorSedanMiniMicrocar),
            42 => Some(Self::_4DoorSedanEconomyCompact),
            43 => Some(Self::_4DoorSedanIntermediateStandard),
            44 => Some(Self::_4DoorSedanFullPremiumLuxury),
            45 => Some(Self::_4DoorSedanOversize),
            50 => Some(Self::_5DoorHatchback),
            51 => Some(Self::_5DoorHatchbackMiniMicrocar),
            52 => Some(Self::_5DoorHatchbackEconomyCompact),
            53 => Some(Self::_5DoorHatchbackIntermediateStandard),
            54 => Some(Self::_5DoorHatchbackFullPremiumLuxury),
            60 => Some(Self::Wagon),
            62 => Some(Self::WagonEconomyCompact),
            63 => Some(Self::WagonIntermediateStandard),
            64 => Some(Self::WagonFullPremiumLuxury),
            70 => Some(Self::Minivan),
            80 => Some(Self::Limousine),
            84 => Some(Self::LimousineFullPremiumLuxury),
            85 => Some(Self::LimousineOversize),
            90 => Some(Self::Sports),
            100 => Some(Self::Convertible),
            101 => Some(Self::ConvertibleMiniMicrocar),
            102 => Some(Self::ConvertibleEconomyCompact),
            103 => Some(Self::ConvertibleIntermediateStandard),
            104 => Some(Self::ConvertibleFullPremiumLuxury),
            110 => Some(Self::SportsUtilityVehicle),
            112 => Some(Self::SportsUtilityVehicleSuvEconomyCompact),
            113 => Some(Self::SportsUtilityVehicleSuvIntermediateStandard),
            114 => Some(Self::SportsUtilityVehicleSuvFullPremiumLuxury),
            115 => Some(Self::SportsUtilityVehicle2),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Generic => "Generic",
            Self::GenericMiniMicrocar => "Generic, Mini/Microcar (Tiny)",
            Self::GenericEconomyCompact => "Generic, Economy/Compact (Small)",
            Self::GenericIntermediateStandard => "Generic, Intermediate/Standard (Medium)",
            Self::GenericFullPremiumLuxury => "Generic, Full/Premium/Luxury (Large)",
            Self::GenericOversize => "Generic, Oversize",
            Self::_2Door => "2-Door (Coupe)",
            Self::_2DoorCoupeMiniMicrocar => "2-Door (Coupe), Mini/Microcar (Tiny)",
            Self::_2DoorCoupeEconomyCompact => "2-Door (Coupe), Economy/Compact (Small)",
            Self::_2DoorCoupeIntermediateStandard => "2-Door (Coupe), Intermediate/Standard (Medium)",
            Self::_3DoorHatchback => "3-Door Hatchback",
            Self::_3DoorHatchbackMiniMicrocar => "3-Door Hatchback, Mini/Microcar (Tiny)",
            Self::_3DoorHatchbackEconomyCompact => "3-Door Hatchback, Economy/Compact (Small)",
            Self::_4DoorSedan => "4-Door Sedan",
            Self::_4DoorSedanMiniMicrocar => "4-Door Sedan, Mini/Microcar (Tiny)",
            Self::_4DoorSedanEconomyCompact => "4-Door Sedan, Economy/Compact (Small)",
            Self::_4DoorSedanIntermediateStandard => "4-Door Sedan, Intermediate/Standard (Medium)",
            Self::_4DoorSedanFullPremiumLuxury => "4-Door Sedan, Full/Premium/Luxury (Large)",
            Self::_4DoorSedanOversize => "4-Door Sedan, Oversize",
            Self::_5DoorHatchback => "5-Door Hatchback",
            Self::_5DoorHatchbackMiniMicrocar => "5-Door Hatchback, Mini/Microcar (Tiny)",
            Self::_5DoorHatchbackEconomyCompact => "5-Door Hatchback, Economy/Compact (Small)",
            Self::_5DoorHatchbackIntermediateStandard => "5-Door Hatchback, Intermediate/Standard (Medium)",
            Self::_5DoorHatchbackFullPremiumLuxury => "5-Door Hatchback, Full/Premium/Luxury (Large)",
            Self::Wagon => "Wagon",
            Self::WagonEconomyCompact => "Wagon, Economy/Compact (Small)",
            Self::WagonIntermediateStandard => "Wagon, Intermediate/Standard (Medium)",
            Self::WagonFullPremiumLuxury => "Wagon, Full/Premium/Luxury (Large)",
            Self::Minivan => "Minivan",
            Self::Limousine => "Limousine",
            Self::LimousineFullPremiumLuxury => "Limousine, Full/Premium/Luxury (Large)",
            Self::LimousineOversize => "Limousine, Oversize",
            Self::Sports => "Sports (High Performance)",
            Self::Convertible => "Convertible",
            Self::ConvertibleMiniMicrocar => "Convertible, Mini/Microcar (Tiny)",
            Self::ConvertibleEconomyCompact => "Convertible, Economy/Compact (Small)",
            Self::ConvertibleIntermediateStandard => "Convertible, Intermediate/Standard (Medium)",
            Self::ConvertibleFullPremiumLuxury => "Convertible, Full/Premium/Luxury (Large)",
            Self::SportsUtilityVehicle => "Sports Utility Vehicle (SUV)",
            Self::SportsUtilityVehicleSuvEconomyCompact => "Sports Utility Vehicle (SUV), Economy/Compact (Small)",
            Self::SportsUtilityVehicleSuvIntermediateStandard => "Sports Utility Vehicle (SUV), Intermediate/Standard (Medium)",
            Self::SportsUtilityVehicleSuvFullPremiumLuxury => "Sports Utility Vehicle (SUV), Full/Premium/Luxury (Large)",
            Self::SportsUtilityVehicle2 => "Sports Utility Vehicle (SUV), Oversize",
        }
    }
}


impl Marshal for PlatformLandCarSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformLandCarSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformLandCarSubcategories {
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
        let original = PlatformLandCarSubcategories::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformLandCarSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformLandCarSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformLandCarSubcategories::Other);
    }
}
