use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Land-Construction Specialty Vehicle Subcategories [UID 434] (SISO-REF-010 uid 434)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformLandConstructionSpecialtyVehicleSubcategories {
    #[default]
    Other = 0,
    Tug = 1,
    Forklift = 2,
    Loader = 3,
    LoaderBackhoe = 4,
    CraneTractorMounted = 5,
    CraneWheeled = 6,
    Grader = 7,
    RoadRollerOther = 8,
    RoadRollerDoubleDrumSmooth = 9,
    RoadRollerSingleDrumSmooth = 10,
    RoadRollerDoubleDrumSheeps = 11,
    RoadRollerSingleDrumSheeps = 12,
    RoadRollerPneumaticTired = 13,
    ExcavatorOther = 14,
    ExcavatorDragline = 15,
    ExcavatorLongReach = 16,
    ExcavatorMobileTire = 17,
    MiniExcavator = 18,
    ExcavatorGiant = 19,
    BulldozerTractorMounted = 20,
    BulldozerTracked = 21,
    Scraper = 22,
    SkidSteer = 23,
    DumpTruckOther = 24,
    DumpTruckArticulated = 25,
    DumpTruckTransfer = 26,
    DumpTruckSuper = 27,
    DumpTruckOffRoad = 28,
    Paver = 29,
    DrillingMachine = 30,
    ConcreteMixerOther = 31,
    ConcreteMixerRearDischarge = 32,
    ConcreteMixerFrontDischarge = 33,
    ConcreteMixerSixAxle = 34,
    ConcreteMixerLongReachBoom = 35,
    ConcreteMixerVolumetric = 36,
    TrencherChain = 37,
    TrencherRockwheel = 38,
    Snowcat = 39,
    CraneTracked = 40,
    CraneShovel = 41,
    SweeperRotary = 42,
    RollerVibratoryCompactor = 43,
    ForkLiftTruck = 44,
    ForkLiftRoughtTerrain = 45,
    Transloader = 46,
    TruckWaterConstruction = 47,
    TruckFuelDelivery = 48,
    TruckSawmill = 49,
    TruckLineMarkingConstruction = 50,
    TractorIndustrial = 51,
    CompactorHighSpeed = 52,
    TruckDrilling = 53,
    TruckDrillingSupport = 54,
    CraneConstruction = 55,
}

impl PlatformLandConstructionSpecialtyVehicleSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Tug),
            2 => Some(Self::Forklift),
            3 => Some(Self::Loader),
            4 => Some(Self::LoaderBackhoe),
            5 => Some(Self::CraneTractorMounted),
            6 => Some(Self::CraneWheeled),
            7 => Some(Self::Grader),
            8 => Some(Self::RoadRollerOther),
            9 => Some(Self::RoadRollerDoubleDrumSmooth),
            10 => Some(Self::RoadRollerSingleDrumSmooth),
            11 => Some(Self::RoadRollerDoubleDrumSheeps),
            12 => Some(Self::RoadRollerSingleDrumSheeps),
            13 => Some(Self::RoadRollerPneumaticTired),
            14 => Some(Self::ExcavatorOther),
            15 => Some(Self::ExcavatorDragline),
            16 => Some(Self::ExcavatorLongReach),
            17 => Some(Self::ExcavatorMobileTire),
            18 => Some(Self::MiniExcavator),
            19 => Some(Self::ExcavatorGiant),
            20 => Some(Self::BulldozerTractorMounted),
            21 => Some(Self::BulldozerTracked),
            22 => Some(Self::Scraper),
            23 => Some(Self::SkidSteer),
            24 => Some(Self::DumpTruckOther),
            25 => Some(Self::DumpTruckArticulated),
            26 => Some(Self::DumpTruckTransfer),
            27 => Some(Self::DumpTruckSuper),
            28 => Some(Self::DumpTruckOffRoad),
            29 => Some(Self::Paver),
            30 => Some(Self::DrillingMachine),
            31 => Some(Self::ConcreteMixerOther),
            32 => Some(Self::ConcreteMixerRearDischarge),
            33 => Some(Self::ConcreteMixerFrontDischarge),
            34 => Some(Self::ConcreteMixerSixAxle),
            35 => Some(Self::ConcreteMixerLongReachBoom),
            36 => Some(Self::ConcreteMixerVolumetric),
            37 => Some(Self::TrencherChain),
            38 => Some(Self::TrencherRockwheel),
            39 => Some(Self::Snowcat),
            40 => Some(Self::CraneTracked),
            41 => Some(Self::CraneShovel),
            42 => Some(Self::SweeperRotary),
            43 => Some(Self::RollerVibratoryCompactor),
            44 => Some(Self::ForkLiftTruck),
            45 => Some(Self::ForkLiftRoughtTerrain),
            46 => Some(Self::Transloader),
            47 => Some(Self::TruckWaterConstruction),
            48 => Some(Self::TruckFuelDelivery),
            49 => Some(Self::TruckSawmill),
            50 => Some(Self::TruckLineMarkingConstruction),
            51 => Some(Self::TractorIndustrial),
            52 => Some(Self::CompactorHighSpeed),
            53 => Some(Self::TruckDrilling),
            54 => Some(Self::TruckDrillingSupport),
            55 => Some(Self::CraneConstruction),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Tug => "Tug",
            Self::Forklift => "Forklift",
            Self::Loader => "Loader",
            Self::LoaderBackhoe => "Loader, Backhoe",
            Self::CraneTractorMounted => "Crane, Tractor Mounted",
            Self::CraneWheeled => "Crane, Wheeled",
            Self::Grader => "Grader",
            Self::RoadRollerOther => "Road Roller, Other",
            Self::RoadRollerDoubleDrumSmooth => "Road Roller, Double Drum, Smooth",
            Self::RoadRollerSingleDrumSmooth => "Road Roller, Single Drum, Smooth",
            Self::RoadRollerDoubleDrumSheeps => "Road Roller, Double Drum, Sheeps",
            Self::RoadRollerSingleDrumSheeps => "Road Roller, Single Drum, Sheeps",
            Self::RoadRollerPneumaticTired => "Road Roller, Pneumatic Tired",
            Self::ExcavatorOther => "Excavator, Other",
            Self::ExcavatorDragline => "Excavator, Dragline",
            Self::ExcavatorLongReach => "Excavator, Long Reach",
            Self::ExcavatorMobileTire => "Excavator, Mobile Tire",
            Self::MiniExcavator => "Mini Excavator",
            Self::ExcavatorGiant => "Excavator Giant",
            Self::BulldozerTractorMounted => "Bulldozer, Tractor Mounted",
            Self::BulldozerTracked => "Bulldozer, Tracked",
            Self::Scraper => "Scraper",
            Self::SkidSteer => "Skid Steer",
            Self::DumpTruckOther => "Dump Truck, Other",
            Self::DumpTruckArticulated => "Dump Truck, Articulated",
            Self::DumpTruckTransfer => "Dump Truck, Transfer",
            Self::DumpTruckSuper => "Dump Truck, Super",
            Self::DumpTruckOffRoad => "Dump Truck, Off Road",
            Self::Paver => "Paver",
            Self::DrillingMachine => "Drilling Machine",
            Self::ConcreteMixerOther => "Concrete Mixer, Other",
            Self::ConcreteMixerRearDischarge => "Concrete Mixer, Rear Discharge",
            Self::ConcreteMixerFrontDischarge => "Concrete Mixer, Front Discharge",
            Self::ConcreteMixerSixAxle => "Concrete Mixer, Six Axle",
            Self::ConcreteMixerLongReachBoom => "Concrete Mixer, Long Reach Boom",
            Self::ConcreteMixerVolumetric => "Concrete Mixer, Volumetric",
            Self::TrencherChain => "Trencher, Chain",
            Self::TrencherRockwheel => "Trencher, Rockwheel",
            Self::Snowcat => "Snowcat",
            Self::CraneTracked => "Crane, Tracked",
            Self::CraneShovel => "Crane, Shovel",
            Self::SweeperRotary => "Sweeper, Rotary",
            Self::RollerVibratoryCompactor => "Roller, Vibratory Compactor",
            Self::ForkLiftTruck => "Fork Lift, Truck",
            Self::ForkLiftRoughtTerrain => "Fork Lift, Rought Terrain",
            Self::Transloader => "Transloader",
            Self::TruckWaterConstruction => "Truck, Water, Construction",
            Self::TruckFuelDelivery => "Truck, Fuel Delivery",
            Self::TruckSawmill => "Truck, Sawmill",
            Self::TruckLineMarkingConstruction => "Truck, Line Marking, Construction",
            Self::TractorIndustrial => "Tractor, Industrial",
            Self::CompactorHighSpeed => "Compactor, High Speed",
            Self::TruckDrilling => "Truck, Drilling",
            Self::TruckDrillingSupport => "Truck, Drilling Support",
            Self::CraneConstruction => "Crane, Construction",
        }
    }
}


impl Marshal for PlatformLandConstructionSpecialtyVehicleSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformLandConstructionSpecialtyVehicleSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformLandConstructionSpecialtyVehicleSubcategories {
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
        let original = PlatformLandConstructionSpecialtyVehicleSubcategories::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformLandConstructionSpecialtyVehicleSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformLandConstructionSpecialtyVehicleSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformLandConstructionSpecialtyVehicleSubcategories::Other);
    }
}
