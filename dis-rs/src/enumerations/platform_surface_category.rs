use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Surface Category [UID 11] (SISO-REF-010 uid 11)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformSurfaceCategory {
    #[default]
    Other = 0,
    Carrier = 1,
    CommandShipCruiser = 2,
    GuidedMissileCruiser = 3,
    GuidedMissileDestroyer = 4,
    Destroyer = 5,
    GuidedMissileFrigate = 6,
    LightPatrolCraft = 7,
    MineCountermeasureShipCraft = 8,
    DockLandingShip = 9,
    TankLandingShip = 10,
    LandingCraft = 11,
    LightCarrier = 12,
    CruiserHelicopterCarrier = 13,
    Hydrofoil = 14,
    AirCushionSurfaceEffect = 15,
    Auxiliary = 16,
    AuxiliaryMerchantMarine = 17,
    Utility = 18,
    UnmannedSurfaceVehicle = 19,
    LittoralCombatShips = 20,
    SurveillanceShip = 21,
    Frigate = 50,
    Battleship = 51,
    HeavyCruiser = 52,
    DestroyerTender = 53,
    AmphibiousAssaultShip = 54,
    AmphibiousCargoShip = 55,
    AmphibiousTransportDock = 56,
    AmmunitionShip = 57,
    CombatStoresShip = 58,
    SurveillanceTowedArraySonarSystem = 59,
    FastCombatSupportShip = 60,
    NonCombatantShip = 61,
    CoastGuardCutters = 62,
    CoastGuardBoats = 63,
    FastAttackCraft = 64,
    InflatableBoat = 65,
    PassengerVessel = 80,
    DryCargoShip = 81,
    Tanker = 82,
    OffshoreSupportVessel = 83,
    PrivateMotorboat = 84,
    PrivateSailboat = 85,
    FishingVessel = 86,
    OtherVessels = 87,
    HumanPoweredWatercraft = 88,
    SearchAndRescueVessels = 100,
    LifeSavingEquipment = 101,
}

impl PlatformSurfaceCategory {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Carrier),
            2 => Some(Self::CommandShipCruiser),
            3 => Some(Self::GuidedMissileCruiser),
            4 => Some(Self::GuidedMissileDestroyer),
            5 => Some(Self::Destroyer),
            6 => Some(Self::GuidedMissileFrigate),
            7 => Some(Self::LightPatrolCraft),
            8 => Some(Self::MineCountermeasureShipCraft),
            9 => Some(Self::DockLandingShip),
            10 => Some(Self::TankLandingShip),
            11 => Some(Self::LandingCraft),
            12 => Some(Self::LightCarrier),
            13 => Some(Self::CruiserHelicopterCarrier),
            14 => Some(Self::Hydrofoil),
            15 => Some(Self::AirCushionSurfaceEffect),
            16 => Some(Self::Auxiliary),
            17 => Some(Self::AuxiliaryMerchantMarine),
            18 => Some(Self::Utility),
            19 => Some(Self::UnmannedSurfaceVehicle),
            20 => Some(Self::LittoralCombatShips),
            21 => Some(Self::SurveillanceShip),
            50 => Some(Self::Frigate),
            51 => Some(Self::Battleship),
            52 => Some(Self::HeavyCruiser),
            53 => Some(Self::DestroyerTender),
            54 => Some(Self::AmphibiousAssaultShip),
            55 => Some(Self::AmphibiousCargoShip),
            56 => Some(Self::AmphibiousTransportDock),
            57 => Some(Self::AmmunitionShip),
            58 => Some(Self::CombatStoresShip),
            59 => Some(Self::SurveillanceTowedArraySonarSystem),
            60 => Some(Self::FastCombatSupportShip),
            61 => Some(Self::NonCombatantShip),
            62 => Some(Self::CoastGuardCutters),
            63 => Some(Self::CoastGuardBoats),
            64 => Some(Self::FastAttackCraft),
            65 => Some(Self::InflatableBoat),
            80 => Some(Self::PassengerVessel),
            81 => Some(Self::DryCargoShip),
            82 => Some(Self::Tanker),
            83 => Some(Self::OffshoreSupportVessel),
            84 => Some(Self::PrivateMotorboat),
            85 => Some(Self::PrivateSailboat),
            86 => Some(Self::FishingVessel),
            87 => Some(Self::OtherVessels),
            88 => Some(Self::HumanPoweredWatercraft),
            100 => Some(Self::SearchAndRescueVessels),
            101 => Some(Self::LifeSavingEquipment),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Carrier => "Carrier",
            Self::CommandShipCruiser => "Command Ship/Cruiser",
            Self::GuidedMissileCruiser => "Guided Missile Cruiser",
            Self::GuidedMissileDestroyer => "Guided Missile Destroyer (DDG)",
            Self::Destroyer => "Destroyer (DD)",
            Self::GuidedMissileFrigate => "Guided Missile Frigate (FFG)",
            Self::LightPatrolCraft => "Light/Patrol Craft",
            Self::MineCountermeasureShipCraft => "Mine Countermeasure Ship/Craft",
            Self::DockLandingShip => "Dock Landing Ship",
            Self::TankLandingShip => "Tank Landing Ship",
            Self::LandingCraft => "Landing Craft",
            Self::LightCarrier => "Light Carrier",
            Self::CruiserHelicopterCarrier => "Cruiser/Helicopter Carrier",
            Self::Hydrofoil => "Hydrofoil",
            Self::AirCushionSurfaceEffect => "Air Cushion/Surface Effect",
            Self::Auxiliary => "Auxiliary",
            Self::AuxiliaryMerchantMarine => "Auxiliary, Merchant Marine",
            Self::Utility => "Utility",
            Self::UnmannedSurfaceVehicle => "Unmanned Surface Vehicle (USV)",
            Self::LittoralCombatShips => "Littoral Combat Ships (LCS)",
            Self::SurveillanceShip => "Surveillance Ship",
            Self::Frigate => "Frigate (including Corvette)",
            Self::Battleship => "Battleship",
            Self::HeavyCruiser => "Heavy Cruiser",
            Self::DestroyerTender => "Destroyer Tender",
            Self::AmphibiousAssaultShip => "Amphibious Assault Ship",
            Self::AmphibiousCargoShip => "Amphibious Cargo Ship",
            Self::AmphibiousTransportDock => "Amphibious Transport Dock",
            Self::AmmunitionShip => "Ammunition Ship",
            Self::CombatStoresShip => "Combat Stores Ship",
            Self::SurveillanceTowedArraySonarSystem => "Surveillance Towed Array Sonar System (SURTASS)",
            Self::FastCombatSupportShip => "Fast Combat Support Ship",
            Self::NonCombatantShip => "Non-Combatant Ship",
            Self::CoastGuardCutters => "Coast Guard Cutters",
            Self::CoastGuardBoats => "Coast Guard Boats",
            Self::FastAttackCraft => "Fast Attack Craft",
            Self::InflatableBoat => "Inflatable Boat",
            Self::PassengerVessel => "Passenger Vessel (Group 1 Merchant)",
            Self::DryCargoShip => "Dry Cargo Ship (Group 2 Merchant)",
            Self::Tanker => "Tanker (Group 3 Merchant)",
            Self::OffshoreSupportVessel => "Offshore Support Vessel",
            Self::PrivateMotorboat => "Private Motorboat",
            Self::PrivateSailboat => "Private Sailboat",
            Self::FishingVessel => "Fishing Vessel",
            Self::OtherVessels => "Other Vessels",
            Self::HumanPoweredWatercraft => "Human-Powered Watercraft",
            Self::SearchAndRescueVessels => "Search and Rescue Vessels",
            Self::LifeSavingEquipment => "Life-Saving Equipment",
        }
    }
}


impl Marshal for PlatformSurfaceCategory {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformSurfaceCategory {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformSurfaceCategory {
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
        let original = PlatformSurfaceCategory::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformSurfaceCategory::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformSurfaceCategory::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformSurfaceCategory::Other);
    }
}
