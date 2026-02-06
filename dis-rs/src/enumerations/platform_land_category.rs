use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Land Category [UID 9] (SISO-REF-010 uid 9)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformLandCategory {
    #[default]
    Other = 0,
    Tank = 1,
    ArmoredFightingVehicle = 2,
    ArmoredUtilityVehicle = 3,
    SelfPropelledArtillery = 4,
    TowedArtillery = 5,
    SmallWheeledUtilityVehicle = 6,
    LargeWheeledUtilityVehicle = 7,
    SmallTrackedUtilityVehicle = 8,
    LargeTrackedUtilityVehicle = 9,
    Mortar = 10,
    MinePlow = 11,
    MineRake = 12,
    MineRoller = 13,
    CargoTrailer = 14,
    FuelTrailer = 15,
    GeneratorTrailer = 16,
    WaterTrailer = 17,
    EngineerEquipment = 18,
    HeavyEquipmentTransportTrailer = 19,
    MaintenanceEquipmentTrailer = 20,
    Limber = 21,
    ChemicalDecontaminationTrailer = 22,
    WarningSystem = 23,
    TrainEngine = 24,
    TrainCar = 25,
    TrainCaboose = 26,
    CivilianVehicle = 27,
    AirDefenseMissileDefenseUnitEquipment = 28,
    CommandControlCommunicationsAndIntelligence = 29,
    OperationsFacility = 30,
    IntelligenceFacility = 31,
    SurveillanceFacility = 32,
    CommunicationsFacility = 33,
    CommandFacility = 34,
    C4iFacility = 35,
    ControlFacility = 36,
    FireControlFacility = 37,
    MissileDefenseFacility = 38,
    FieldCommandPost = 39,
    ObservationPost = 40,
    MineFlail = 41,
    FixedBarrelTurretGun = 42,
    FixedMissileLauncher = 43,
    Unmanned = 50,
    Motorcycle = 80,
    Car = 81,
    Bus = 82,
    SingleUnitCargoTruck = 83,
    SingleUnitUtilityEmergencyTruck = 84,
    MultipleUnitCargoTruck = 85,
    MultipleUnitUtilityEmergencyTruck = 86,
    ConstructionSpecialtyVehicle = 87,
    FarmSpecialtyVehicle = 88,
    Trailer = 89,
    Recreational = 90,
    NonMotorized = 91,
    Trains = 92,
    UtilityEmergencyCar = 93,
}

impl PlatformLandCategory {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Tank),
            2 => Some(Self::ArmoredFightingVehicle),
            3 => Some(Self::ArmoredUtilityVehicle),
            4 => Some(Self::SelfPropelledArtillery),
            5 => Some(Self::TowedArtillery),
            6 => Some(Self::SmallWheeledUtilityVehicle),
            7 => Some(Self::LargeWheeledUtilityVehicle),
            8 => Some(Self::SmallTrackedUtilityVehicle),
            9 => Some(Self::LargeTrackedUtilityVehicle),
            10 => Some(Self::Mortar),
            11 => Some(Self::MinePlow),
            12 => Some(Self::MineRake),
            13 => Some(Self::MineRoller),
            14 => Some(Self::CargoTrailer),
            15 => Some(Self::FuelTrailer),
            16 => Some(Self::GeneratorTrailer),
            17 => Some(Self::WaterTrailer),
            18 => Some(Self::EngineerEquipment),
            19 => Some(Self::HeavyEquipmentTransportTrailer),
            20 => Some(Self::MaintenanceEquipmentTrailer),
            21 => Some(Self::Limber),
            22 => Some(Self::ChemicalDecontaminationTrailer),
            23 => Some(Self::WarningSystem),
            24 => Some(Self::TrainEngine),
            25 => Some(Self::TrainCar),
            26 => Some(Self::TrainCaboose),
            27 => Some(Self::CivilianVehicle),
            28 => Some(Self::AirDefenseMissileDefenseUnitEquipment),
            29 => Some(Self::CommandControlCommunicationsAndIntelligence),
            30 => Some(Self::OperationsFacility),
            31 => Some(Self::IntelligenceFacility),
            32 => Some(Self::SurveillanceFacility),
            33 => Some(Self::CommunicationsFacility),
            34 => Some(Self::CommandFacility),
            35 => Some(Self::C4iFacility),
            36 => Some(Self::ControlFacility),
            37 => Some(Self::FireControlFacility),
            38 => Some(Self::MissileDefenseFacility),
            39 => Some(Self::FieldCommandPost),
            40 => Some(Self::ObservationPost),
            41 => Some(Self::MineFlail),
            42 => Some(Self::FixedBarrelTurretGun),
            43 => Some(Self::FixedMissileLauncher),
            50 => Some(Self::Unmanned),
            80 => Some(Self::Motorcycle),
            81 => Some(Self::Car),
            82 => Some(Self::Bus),
            83 => Some(Self::SingleUnitCargoTruck),
            84 => Some(Self::SingleUnitUtilityEmergencyTruck),
            85 => Some(Self::MultipleUnitCargoTruck),
            86 => Some(Self::MultipleUnitUtilityEmergencyTruck),
            87 => Some(Self::ConstructionSpecialtyVehicle),
            88 => Some(Self::FarmSpecialtyVehicle),
            89 => Some(Self::Trailer),
            90 => Some(Self::Recreational),
            91 => Some(Self::NonMotorized),
            92 => Some(Self::Trains),
            93 => Some(Self::UtilityEmergencyCar),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Tank => "Tank",
            Self::ArmoredFightingVehicle => "Armored Fighting Vehicle",
            Self::ArmoredUtilityVehicle => "Armored Utility Vehicle",
            Self::SelfPropelledArtillery => "Self-Propelled Artillery",
            Self::TowedArtillery => "Towed Artillery",
            Self::SmallWheeledUtilityVehicle => "Small Wheeled Utility Vehicle",
            Self::LargeWheeledUtilityVehicle => "Large Wheeled Utility Vehicle",
            Self::SmallTrackedUtilityVehicle => "Small Tracked Utility Vehicle",
            Self::LargeTrackedUtilityVehicle => "Large Tracked Utility Vehicle",
            Self::Mortar => "Mortar",
            Self::MinePlow => "Mine Plow",
            Self::MineRake => "Mine Rake",
            Self::MineRoller => "Mine Roller",
            Self::CargoTrailer => "Cargo Trailer",
            Self::FuelTrailer => "Fuel Trailer",
            Self::GeneratorTrailer => "Generator Trailer",
            Self::WaterTrailer => "Water Trailer",
            Self::EngineerEquipment => "Engineer Equipment",
            Self::HeavyEquipmentTransportTrailer => "Heavy Equipment Transport Trailer",
            Self::MaintenanceEquipmentTrailer => "Maintenance Equipment Trailer",
            Self::Limber => "Limber",
            Self::ChemicalDecontaminationTrailer => "Chemical Decontamination Trailer",
            Self::WarningSystem => "Warning System",
            Self::TrainEngine => "Train - Engine",
            Self::TrainCar => "Train - Car",
            Self::TrainCaboose => "Train - Caboose",
            Self::CivilianVehicle => "Civilian Vehicle",
            Self::AirDefenseMissileDefenseUnitEquipment => "Air Defense / Missile Defense Unit Equipment",
            Self::CommandControlCommunicationsAndIntelligence => "Command, Control, Communications, and Intelligence (C3I) System",
            Self::OperationsFacility => "Operations Facility",
            Self::IntelligenceFacility => "Intelligence Facility",
            Self::SurveillanceFacility => "Surveillance Facility",
            Self::CommunicationsFacility => "Communications Facility",
            Self::CommandFacility => "Command Facility",
            Self::C4iFacility => "C4I Facility",
            Self::ControlFacility => "Control Facility",
            Self::FireControlFacility => "Fire Control Facility",
            Self::MissileDefenseFacility => "Missile Defense Facility",
            Self::FieldCommandPost => "Field Command Post",
            Self::ObservationPost => "Observation Post",
            Self::MineFlail => "Mine Flail",
            Self::FixedBarrelTurretGun => "Fixed Barrel/Turret Gun",
            Self::FixedMissileLauncher => "Fixed Missile Launcher",
            Self::Unmanned => "Unmanned",
            Self::Motorcycle => "Motorcycle",
            Self::Car => "Car",
            Self::Bus => "Bus",
            Self::SingleUnitCargoTruck => "Single Unit Cargo Truck",
            Self::SingleUnitUtilityEmergencyTruck => "Single Unit Utility/Emergency Truck",
            Self::MultipleUnitCargoTruck => "Multiple Unit Cargo Truck",
            Self::MultipleUnitUtilityEmergencyTruck => "Multiple Unit Utility/Emergency Truck",
            Self::ConstructionSpecialtyVehicle => "Construction Specialty Vehicle",
            Self::FarmSpecialtyVehicle => "Farm Specialty Vehicle",
            Self::Trailer => "Trailer",
            Self::Recreational => "Recreational",
            Self::NonMotorized => "Non-motorized",
            Self::Trains => "Trains",
            Self::UtilityEmergencyCar => "Utility/Emergency Car",
        }
    }
}


impl Marshal for PlatformLandCategory {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformLandCategory {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformLandCategory {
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
        let original = PlatformLandCategory::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformLandCategory::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformLandCategory::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformLandCategory::Other);
    }
}
