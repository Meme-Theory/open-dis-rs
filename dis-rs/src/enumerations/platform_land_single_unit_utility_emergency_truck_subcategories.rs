use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Land-Single Unit Utility Emergency Truck Subcategories [UID 431] (SISO-REF-010 uid 431)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformLandSingleUnitUtilityEmergencyTruckSubcategories {
    #[default]
    Other = 0,
    AmbulanceTruck = 1,
    FireParamedicTruck = 2,
    AmbulanceAdvancedLifeSupport = 3,
    AmbulancePickupTruck = 4,
    FireEngine = 10,
    AerialLadderFireEngine = 11,
    AirportFireEngine = 12,
    WildlandFireEngine = 13,
    FireChief = 14,
    PolicePaddyWagon = 20,
    PoliceSwat = 21,
    PoliceBombSquad = 22,
    PolicePickupTruck = 23,
    Hazmat = 30,
    WreckerNormalHookAndChain = 40,
    WreckerNormalBoom = 41,
    WreckerNormalWheelLift = 42,
    WreckerNormalFlatbed = 43,
    WreckerNormalIntegrated = 44,
    WreckerHeavyHookAndChain = 45,
    WreckerHeavyBoom = 46,
    WreckerHeavyWheelLift = 47,
    WreckerHeavyFlatbed = 48,
    WreckerHeavyIntegrated = 49,
    PostalTruck = 60,
    StreetSweeper = 70,
    StreetSweeperThreeWheeled = 71,
    WasteCollectionOther = 80,
    WasteCollectionFrontLoader = 81,
    WasteCollectionRearLoader = 82,
    WasteCollectionAutomatedSideLoader = 83,
    WasteCollectionPneumaticCollection = 84,
    WasteCollectionGrapple = 85,
    UtilityTruck = 90,
    UtilityTruckWBoom = 91,
    AerialWorkPlatformOther = 100,
    AerialWorkPlatformScissorLift = 101,
    AerialWorkPlatformTelescoping = 102,
    MaintenanceTruck = 120,
    DecontaminationTruck = 121,
    WaterCannonTruck = 122,
    WaterPurificationTruck = 123,
    SmokeGeneratorTruck = 124,
    AutoRickshaw = 150,
}

impl PlatformLandSingleUnitUtilityEmergencyTruckSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::AmbulanceTruck),
            2 => Some(Self::FireParamedicTruck),
            3 => Some(Self::AmbulanceAdvancedLifeSupport),
            4 => Some(Self::AmbulancePickupTruck),
            10 => Some(Self::FireEngine),
            11 => Some(Self::AerialLadderFireEngine),
            12 => Some(Self::AirportFireEngine),
            13 => Some(Self::WildlandFireEngine),
            14 => Some(Self::FireChief),
            20 => Some(Self::PolicePaddyWagon),
            21 => Some(Self::PoliceSwat),
            22 => Some(Self::PoliceBombSquad),
            23 => Some(Self::PolicePickupTruck),
            30 => Some(Self::Hazmat),
            40 => Some(Self::WreckerNormalHookAndChain),
            41 => Some(Self::WreckerNormalBoom),
            42 => Some(Self::WreckerNormalWheelLift),
            43 => Some(Self::WreckerNormalFlatbed),
            44 => Some(Self::WreckerNormalIntegrated),
            45 => Some(Self::WreckerHeavyHookAndChain),
            46 => Some(Self::WreckerHeavyBoom),
            47 => Some(Self::WreckerHeavyWheelLift),
            48 => Some(Self::WreckerHeavyFlatbed),
            49 => Some(Self::WreckerHeavyIntegrated),
            60 => Some(Self::PostalTruck),
            70 => Some(Self::StreetSweeper),
            71 => Some(Self::StreetSweeperThreeWheeled),
            80 => Some(Self::WasteCollectionOther),
            81 => Some(Self::WasteCollectionFrontLoader),
            82 => Some(Self::WasteCollectionRearLoader),
            83 => Some(Self::WasteCollectionAutomatedSideLoader),
            84 => Some(Self::WasteCollectionPneumaticCollection),
            85 => Some(Self::WasteCollectionGrapple),
            90 => Some(Self::UtilityTruck),
            91 => Some(Self::UtilityTruckWBoom),
            100 => Some(Self::AerialWorkPlatformOther),
            101 => Some(Self::AerialWorkPlatformScissorLift),
            102 => Some(Self::AerialWorkPlatformTelescoping),
            120 => Some(Self::MaintenanceTruck),
            121 => Some(Self::DecontaminationTruck),
            122 => Some(Self::WaterCannonTruck),
            123 => Some(Self::WaterPurificationTruck),
            124 => Some(Self::SmokeGeneratorTruck),
            150 => Some(Self::AutoRickshaw),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::AmbulanceTruck => "Ambulance Truck",
            Self::FireParamedicTruck => "Fire/Paramedic Truck",
            Self::AmbulanceAdvancedLifeSupport => "Ambulance, Advanced Life Support",
            Self::AmbulancePickupTruck => "Ambulance Pickup Truck",
            Self::FireEngine => "Fire Engine",
            Self::AerialLadderFireEngine => "Aerial Ladder Fire Engine",
            Self::AirportFireEngine => "Airport Fire Engine",
            Self::WildlandFireEngine => "Wildland Fire Engine",
            Self::FireChief => "Fire Chief",
            Self::PolicePaddyWagon => "Police Paddy Wagon",
            Self::PoliceSwat => "Police, SWAT",
            Self::PoliceBombSquad => "Police, Bomb Squad",
            Self::PolicePickupTruck => "Police, Pickup Truck",
            Self::Hazmat => "Hazmat",
            Self::WreckerNormalHookAndChain => "Wrecker, Normal Hook and Chain",
            Self::WreckerNormalBoom => "Wrecker, Normal Boom",
            Self::WreckerNormalWheelLift => "Wrecker, Normal Wheel Lift",
            Self::WreckerNormalFlatbed => "Wrecker, Normal Flatbed",
            Self::WreckerNormalIntegrated => "Wrecker, Normal Integrated",
            Self::WreckerHeavyHookAndChain => "Wrecker, Heavy Hook and Chain",
            Self::WreckerHeavyBoom => "Wrecker, Heavy Boom",
            Self::WreckerHeavyWheelLift => "Wrecker, Heavy Wheel Lift",
            Self::WreckerHeavyFlatbed => "Wrecker, Heavy Flatbed",
            Self::WreckerHeavyIntegrated => "Wrecker, Heavy Integrated",
            Self::PostalTruck => "Postal Truck",
            Self::StreetSweeper => "Street Sweeper",
            Self::StreetSweeperThreeWheeled => "Street Sweeper, Three Wheeled",
            Self::WasteCollectionOther => "Waste Collection, Other",
            Self::WasteCollectionFrontLoader => "Waste Collection, Front Loader",
            Self::WasteCollectionRearLoader => "Waste Collection, Rear Loader",
            Self::WasteCollectionAutomatedSideLoader => "Waste Collection, Automated Side Loader",
            Self::WasteCollectionPneumaticCollection => "Waste Collection, Pneumatic Collection",
            Self::WasteCollectionGrapple => "Waste Collection, Grapple",
            Self::UtilityTruck => "Utility Truck",
            Self::UtilityTruckWBoom => "Utility Truck w/ Boom",
            Self::AerialWorkPlatformOther => "Aerial Work Platform, Other",
            Self::AerialWorkPlatformScissorLift => "Aerial Work Platform, Scissor Lift",
            Self::AerialWorkPlatformTelescoping => "Aerial Work Platform, Telescoping",
            Self::MaintenanceTruck => "Maintenance Truck",
            Self::DecontaminationTruck => "Decontamination Truck",
            Self::WaterCannonTruck => "Water Cannon Truck",
            Self::WaterPurificationTruck => "Water Purification Truck",
            Self::SmokeGeneratorTruck => "Smoke Generator Truck",
            Self::AutoRickshaw => "Auto Rickshaw",
        }
    }
}


impl Marshal for PlatformLandSingleUnitUtilityEmergencyTruckSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformLandSingleUnitUtilityEmergencyTruckSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformLandSingleUnitUtilityEmergencyTruckSubcategories {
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
        let original = PlatformLandSingleUnitUtilityEmergencyTruckSubcategories::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformLandSingleUnitUtilityEmergencyTruckSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformLandSingleUnitUtilityEmergencyTruckSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformLandSingleUnitUtilityEmergencyTruckSubcategories::Other);
    }
}
