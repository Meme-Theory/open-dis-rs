use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Land-Non-motorized Subcategories [UID 438] (SISO-REF-010 uid 438)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformLandNonMotorizedSubcategories {
    #[default]
    Other = 0,
    Unicycle = 1,
    Bicycle = 2,
    BicycleMountain = 3,
    BicycleRacing = 4,
    Tricycle = 5,
    Quadricycle = 6,
    RickshawTwoPerson = 7,
    RickshawOnePerson = 8,
    TandemBicycle = 9,
    CycleTrailer = 10,
    CycleSidecar = 11,
    Sled = 12,
    Skis = 13,
    Snowboard = 14,
    Skateboard = 15,
    Skates = 16,
    SkatesInLine = 17,
    WagonCart = 18,
    Dolly = 19,
    Handtruck = 20,
    PushCart = 21,
    Wheelbarrow = 22,
    KickScooter = 23,
    Wheelchair = 24,
}

impl PlatformLandNonMotorizedSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Unicycle),
            2 => Some(Self::Bicycle),
            3 => Some(Self::BicycleMountain),
            4 => Some(Self::BicycleRacing),
            5 => Some(Self::Tricycle),
            6 => Some(Self::Quadricycle),
            7 => Some(Self::RickshawTwoPerson),
            8 => Some(Self::RickshawOnePerson),
            9 => Some(Self::TandemBicycle),
            10 => Some(Self::CycleTrailer),
            11 => Some(Self::CycleSidecar),
            12 => Some(Self::Sled),
            13 => Some(Self::Skis),
            14 => Some(Self::Snowboard),
            15 => Some(Self::Skateboard),
            16 => Some(Self::Skates),
            17 => Some(Self::SkatesInLine),
            18 => Some(Self::WagonCart),
            19 => Some(Self::Dolly),
            20 => Some(Self::Handtruck),
            21 => Some(Self::PushCart),
            22 => Some(Self::Wheelbarrow),
            23 => Some(Self::KickScooter),
            24 => Some(Self::Wheelchair),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Unicycle => "Unicycle",
            Self::Bicycle => "Bicycle",
            Self::BicycleMountain => "Bicycle, Mountain",
            Self::BicycleRacing => "Bicycle, Racing",
            Self::Tricycle => "Tricycle",
            Self::Quadricycle => "Quadricycle",
            Self::RickshawTwoPerson => "Rickshaw, Two Person",
            Self::RickshawOnePerson => "Rickshaw, One Person",
            Self::TandemBicycle => "Tandem Bicycle",
            Self::CycleTrailer => "Cycle Trailer",
            Self::CycleSidecar => "Cycle Sidecar",
            Self::Sled => "Sled",
            Self::Skis => "Skis",
            Self::Snowboard => "Snowboard",
            Self::Skateboard => "Skateboard",
            Self::Skates => "Skates",
            Self::SkatesInLine => "Skates, In-Line",
            Self::WagonCart => "Wagon Cart",
            Self::Dolly => "Dolly",
            Self::Handtruck => "Handtruck",
            Self::PushCart => "Push Cart",
            Self::Wheelbarrow => "Wheelbarrow",
            Self::KickScooter => "Kick Scooter",
            Self::Wheelchair => "Wheelchair",
        }
    }
}


impl Marshal for PlatformLandNonMotorizedSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformLandNonMotorizedSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformLandNonMotorizedSubcategories {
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
        let original = PlatformLandNonMotorizedSubcategories::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformLandNonMotorizedSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformLandNonMotorizedSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformLandNonMotorizedSubcategories::Other);
    }
}
