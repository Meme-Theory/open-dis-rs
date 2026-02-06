use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Land-Single Unit Cargo Truck Subcategories [UID 430] (SISO-REF-010 uid 430)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformLandSingleUnitCargoTruckSubcategories {
    #[default]
    Other = 0,
    PickupTruckMini = 1,
    PickupTruckMidSize = 2,
    PickupTruckFullSize = 3,
    PickupTruckCrewCab = 4,
    PickupTruckExtendedCab = 5,
    PickupTruckLongBed = 6,
    PickupTruckCabForward = 7,
    CargoTruck = 10,
    CargoTruckUpTo25Ton = 11,
    CargoTruckUpTo5Ton = 12,
    CargoTruckUpTo75Ton = 13,
    CargoTruckUpTo10Ton = 14,
    CargoTruckOver10Ton = 15,
    Tanker = 20,
    SemiTrailerCab = 30,
    Van = 70,
    VanExtended = 71,
    VanCompact = 72,
    VanWheelchair = 73,
    VanDelivery = 74,
    DeliveryTruck = 100,
    DeliveryTruckBox = 101,
    DeliveryTruckFlatbed = 102,
    DeliveryTruckStakeBed = 103,
    MessTruck = 104,
    TruckPalletisedLoadSystem = 105,
    TruckPetroleumOilAndLubricantsPolPalletisedLoadSystem = 106,
    TruckPetroleumOilAndLubricants = 107,
    RefrigeratedTruckSmall = 108,
    RefrigeratedTruckMedium = 109,
    RefrigeratedTruckLarge = 110,
}

impl PlatformLandSingleUnitCargoTruckSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::PickupTruckMini),
            2 => Some(Self::PickupTruckMidSize),
            3 => Some(Self::PickupTruckFullSize),
            4 => Some(Self::PickupTruckCrewCab),
            5 => Some(Self::PickupTruckExtendedCab),
            6 => Some(Self::PickupTruckLongBed),
            7 => Some(Self::PickupTruckCabForward),
            10 => Some(Self::CargoTruck),
            11 => Some(Self::CargoTruckUpTo25Ton),
            12 => Some(Self::CargoTruckUpTo5Ton),
            13 => Some(Self::CargoTruckUpTo75Ton),
            14 => Some(Self::CargoTruckUpTo10Ton),
            15 => Some(Self::CargoTruckOver10Ton),
            20 => Some(Self::Tanker),
            30 => Some(Self::SemiTrailerCab),
            70 => Some(Self::Van),
            71 => Some(Self::VanExtended),
            72 => Some(Self::VanCompact),
            73 => Some(Self::VanWheelchair),
            74 => Some(Self::VanDelivery),
            100 => Some(Self::DeliveryTruck),
            101 => Some(Self::DeliveryTruckBox),
            102 => Some(Self::DeliveryTruckFlatbed),
            103 => Some(Self::DeliveryTruckStakeBed),
            104 => Some(Self::MessTruck),
            105 => Some(Self::TruckPalletisedLoadSystem),
            106 => Some(Self::TruckPetroleumOilAndLubricantsPolPalletisedLoadSystem),
            107 => Some(Self::TruckPetroleumOilAndLubricants),
            108 => Some(Self::RefrigeratedTruckSmall),
            109 => Some(Self::RefrigeratedTruckMedium),
            110 => Some(Self::RefrigeratedTruckLarge),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::PickupTruckMini => "Pickup Truck, Mini",
            Self::PickupTruckMidSize => "Pickup Truck, Mid-Size",
            Self::PickupTruckFullSize => "Pickup Truck, Full-Size",
            Self::PickupTruckCrewCab => "Pickup Truck, Crew Cab",
            Self::PickupTruckExtendedCab => "Pickup Truck, Extended Cab",
            Self::PickupTruckLongBed => "Pickup Truck, Long Bed",
            Self::PickupTruckCabForward => "Pickup Truck, Cab Forward",
            Self::CargoTruck => "Cargo Truck",
            Self::CargoTruckUpTo25Ton => "Cargo Truck, up to 2.5 Ton",
            Self::CargoTruckUpTo5Ton => "Cargo Truck, up to 5 Ton",
            Self::CargoTruckUpTo75Ton => "Cargo Truck, up to 7.5 Ton",
            Self::CargoTruckUpTo10Ton => "Cargo Truck, up to 10 Ton",
            Self::CargoTruckOver10Ton => "Cargo Truck, over 10 Ton",
            Self::Tanker => "Tanker",
            Self::SemiTrailerCab => "Semi-Trailer Cab (w/o Trailer)",
            Self::Van => "Van",
            Self::VanExtended => "Van, Extended",
            Self::VanCompact => "Van, Compact",
            Self::VanWheelchair => "Van, Wheelchair",
            Self::VanDelivery => "Van, Delivery",
            Self::DeliveryTruck => "Delivery Truck",
            Self::DeliveryTruckBox => "Delivery Truck, Box",
            Self::DeliveryTruckFlatbed => "Delivery Truck, Flatbed",
            Self::DeliveryTruckStakeBed => "Delivery Truck, Stake Bed",
            Self::MessTruck => "Mess Truck",
            Self::TruckPalletisedLoadSystem => "Truck, Palletised Load System (PLS)",
            Self::TruckPetroleumOilAndLubricantsPolPalletisedLoadSystem => "Truck, Petroleum, Oil, and Lubricants (POL) Palletised Load System (PLS)",
            Self::TruckPetroleumOilAndLubricants => "Truck, Petroleum, Oil, and Lubricants (POL), Surveillance",
            Self::RefrigeratedTruckSmall => "Refrigerated Truck, Small",
            Self::RefrigeratedTruckMedium => "Refrigerated Truck, Medium",
            Self::RefrigeratedTruckLarge => "Refrigerated Truck, Large",
        }
    }
}


impl Marshal for PlatformLandSingleUnitCargoTruckSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformLandSingleUnitCargoTruckSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformLandSingleUnitCargoTruckSubcategories {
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
        let original = PlatformLandSingleUnitCargoTruckSubcategories::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformLandSingleUnitCargoTruckSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformLandSingleUnitCargoTruckSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformLandSingleUnitCargoTruckSubcategories::Other);
    }
}
