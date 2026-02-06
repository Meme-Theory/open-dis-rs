use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Entity Association-Physical Association Type [UID 323] (SISO-REF-010 uid 323)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EntityAssociationPhysicalAssociationType {
    #[default]
    NotSpecified = 0,
    TowedInAir = 1,
    TowedOnLand = 2,
    TowedOnWaterSurface = 3,
    TowedUnderwater = 4,
    MountedAttached = 5,
    MountedUnattachedAndUnsupported = 6,
    MountedUnattachedAndSupported = 7,
    TowedInAir2 = 8,
    TowedInAir3 = 9,
    TowedInAir4 = 10,
    TowedInAir5 = 11,
    TowedInAir6 = 12,
    TowedInAir7 = 13,
    TowedInAir8 = 14,
    Hoisted = 15,
    RestrainedToALifeForm = 30,
    RestrainedToAPlatform = 31,
    RestrainedToAnObject = 32,
    RefuelingOperation = 61,
    SearchAndRescueBasket = 62,
    SearchAndRescueRescueCollar = 63,
    EngagementObject2IsBeingEngaged = 64,
    ReturnToBaseObject2IsTheDestinationObject = 65,
    LineBetweenCommunicationTowers = 90,
    LineBetweenPowerTowers = 91,
    Indoors = 92,
    TopSurface = 93,
}

impl EntityAssociationPhysicalAssociationType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotSpecified),
            1 => Some(Self::TowedInAir),
            2 => Some(Self::TowedOnLand),
            3 => Some(Self::TowedOnWaterSurface),
            4 => Some(Self::TowedUnderwater),
            5 => Some(Self::MountedAttached),
            6 => Some(Self::MountedUnattachedAndUnsupported),
            7 => Some(Self::MountedUnattachedAndSupported),
            8 => Some(Self::TowedInAir2),
            9 => Some(Self::TowedInAir3),
            10 => Some(Self::TowedInAir4),
            11 => Some(Self::TowedInAir5),
            12 => Some(Self::TowedInAir6),
            13 => Some(Self::TowedInAir7),
            14 => Some(Self::TowedInAir8),
            15 => Some(Self::Hoisted),
            30 => Some(Self::RestrainedToALifeForm),
            31 => Some(Self::RestrainedToAPlatform),
            32 => Some(Self::RestrainedToAnObject),
            61 => Some(Self::RefuelingOperation),
            62 => Some(Self::SearchAndRescueBasket),
            63 => Some(Self::SearchAndRescueRescueCollar),
            64 => Some(Self::EngagementObject2IsBeingEngaged),
            65 => Some(Self::ReturnToBaseObject2IsTheDestinationObject),
            90 => Some(Self::LineBetweenCommunicationTowers),
            91 => Some(Self::LineBetweenPowerTowers),
            92 => Some(Self::Indoors),
            93 => Some(Self::TopSurface),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotSpecified => "Not Specified",
            Self::TowedInAir => "Towed in Air (Single Hook, Not Specified)",
            Self::TowedOnLand => "Towed on Land",
            Self::TowedOnWaterSurface => "Towed on Water Surface",
            Self::TowedUnderwater => "Towed Underwater",
            Self::MountedAttached => "Mounted Attached",
            Self::MountedUnattachedAndUnsupported => "Mounted Unattached and Unsupported",
            Self::MountedUnattachedAndSupported => "Mounted Unattached and Supported",
            Self::TowedInAir2 => "Towed in Air (Center Hook)",
            Self::TowedInAir3 => "Towed in Air (Forward Hook)",
            Self::TowedInAir4 => "Towed in Air (Aft Hook)",
            Self::TowedInAir5 => "Towed in Air (Tandem Hook - Fore and Aft)",
            Self::TowedInAir6 => "Towed in Air (Mismanaged Tandem - Fore and Center)",
            Self::TowedInAir7 => "Towed in Air (Mismanaged Tandem - Center and Aft)",
            Self::TowedInAir8 => "Towed in Air (All Hooks)",
            Self::Hoisted => "Hoisted",
            Self::RestrainedToALifeForm => "Restrained to a Life Form",
            Self::RestrainedToAPlatform => "Restrained to a Platform",
            Self::RestrainedToAnObject => "Restrained to an Object",
            Self::RefuelingOperation => "Refueling Operation",
            Self::SearchAndRescueBasket => "Search and Rescue Basket",
            Self::SearchAndRescueRescueCollar => "Search and Rescue Rescue Collar",
            Self::EngagementObject2IsBeingEngaged => "Engagement/Object 2 is Being Engaged",
            Self::ReturnToBaseObject2IsTheDestinationObject => "Return To Base/Object 2 is the Destination Object",
            Self::LineBetweenCommunicationTowers => "Line between Communication Towers",
            Self::LineBetweenPowerTowers => "Line Between Power Towers",
            Self::Indoors => "Indoors",
            Self::TopSurface => "Top Surface",
        }
    }
}


impl Marshal for EntityAssociationPhysicalAssociationType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EntityAssociationPhysicalAssociationType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotSpecified))
    }
}

impl PduSize for EntityAssociationPhysicalAssociationType {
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
        let original = EntityAssociationPhysicalAssociationType::NotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EntityAssociationPhysicalAssociationType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EntityAssociationPhysicalAssociationType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EntityAssociationPhysicalAssociationType::NotSpecified);
    }
}
