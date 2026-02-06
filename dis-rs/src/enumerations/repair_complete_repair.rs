use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Repair Complete-Repair [UID 64] (SISO-REF-010 uid 64)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RepairCompleteRepair(pub u16);

#[allow(non_upper_case_globals)]
impl RepairCompleteRepair {
    pub const NoRepairsPerformed: Self = Self(0);
    pub const AllRequestedRepairsPerformed: Self = Self(1);
    pub const MotorEngine: Self = Self(10);
    pub const Starter: Self = Self(20);
    pub const Alternator: Self = Self(30);
    pub const Generator: Self = Self(40);
    pub const Battery: Self = Self(50);
    pub const EngineCoolantLeak: Self = Self(60);
    pub const FuelFilter: Self = Self(70);
    pub const TransmissionOilLeak: Self = Self(80);
    pub const EngineOilLeak: Self = Self(90);
    pub const Pumps: Self = Self(100);
    pub const Filters: Self = Self(110);
    pub const Transmission: Self = Self(120);
    pub const Brakes: Self = Self(130);
    pub const SuspensionSystem: Self = Self(140);
    pub const OilFilter: Self = Self(150);
    pub const Hull: Self = Self(1000);
    pub const Airframe: Self = Self(1010);
    pub const TruckBody: Self = Self(1020);
    pub const TankBody: Self = Self(1030);
    pub const TrailerBody: Self = Self(1040);
    pub const Turret: Self = Self(1050);
    pub const Propeller: Self = Self(1500);
    pub const Filters2: Self = Self(1520);
    pub const Wheels: Self = Self(1540);
    pub const Tire: Self = Self(1550);
    pub const Track: Self = Self(1560);
    pub const GunElevationDrive: Self = Self(2000);
    pub const GunStabilizationSystem: Self = Self(2010);
    pub const GunnersPrimarySight: Self = Self(2020);
    pub const CommandersExtensionToTheGps: Self = Self(2030);
    pub const LoadingMechanism: Self = Self(2040);
    pub const GunnersAuxiliarySight: Self = Self(2050);
    pub const GunnersControlPanel: Self = Self(2060);
    pub const GunnersControlAssemblyHandle: Self = Self(2070);
    pub const CommandersControlHandlesAssembly: Self = Self(2090);
    pub const CommandersWeaponStation: Self = Self(2100);
    pub const CommandersIndependentThermalViewer: Self = Self(2110);
    pub const GeneralWeapons: Self = Self(2120);
    pub const FuelTransferPump: Self = Self(4000);
    pub const FuelLines: Self = Self(4010);
    pub const Gauges: Self = Self(4020);
    pub const GeneralFuelSystem: Self = Self(4030);
    pub const ElectronicWarfareSystems: Self = Self(4500);
    pub const DetectionSystems: Self = Self(4600);
    pub const DetectionSystemsRadioFrequency: Self = Self(4610);
    pub const DetectionSystemsMicrowave: Self = Self(4620);
    pub const DetectionSystemsInfrared: Self = Self(4630);
    pub const DetectionSystemsLaser: Self = Self(4640);
    pub const RangeFinders: Self = Self(4700);
    pub const RangeOnlyRadar: Self = Self(4710);
    pub const LaserRangeFinder: Self = Self(4720);
    pub const ElectronicSystems: Self = Self(4800);
    pub const ElectronicsSystemsRadioFrequency: Self = Self(4810);
    pub const ElectronicsSystemsMicrowave: Self = Self(4820);
    pub const ElectronicsSystemsInfrared: Self = Self(4830);
    pub const ElectronicsSystemsLaser: Self = Self(4840);
    pub const Radios: Self = Self(5000);
    pub const CommunicationSystems: Self = Self(5010);
    pub const Intercoms: Self = Self(5100);
    pub const Encoders: Self = Self(5200);
    pub const EncryptionDevices: Self = Self(5250);
    pub const Decoders: Self = Self(5300);
    pub const DecryptionDevices: Self = Self(5350);
    pub const Computers: Self = Self(5500);
    pub const NavigationAndControlSystems: Self = Self(6000);
    pub const FireControlSystems: Self = Self(6500);
    pub const AirSupply: Self = Self(8000);
    pub const Filters3: Self = Self(8010);
    pub const WaterSupply: Self = Self(8020);
    pub const RefrigerationSystem: Self = Self(8030);
    pub const ChemicalBiologicalAndRadiologicalProtection: Self = Self(8040);
    pub const WaterWashDownSystems: Self = Self(8050);
    pub const DecontaminationSystems: Self = Self(8060);
    pub const WaterSupply2: Self = Self(9000);
    pub const CoolingSystem: Self = Self(9010);
    pub const Winches: Self = Self(9020);
    pub const Catapults: Self = Self(9030);
    pub const Cranes: Self = Self(9040);
    pub const Launchers: Self = Self(9050);
    pub const LifeBoats: Self = Self(10000);
    pub const LandingCraft: Self = Self(10010);
    pub const EjectionSeats: Self = Self(10020);

    pub fn description(self) -> &'static str {
        match self.0 {
            0 => "no repairs performed",
            1 => "all requested repairs performed",
            10 => "motor / engine",
            20 => "starter",
            30 => "alternator",
            40 => "generator",
            50 => "battery",
            60 => "engine-coolant leak",
            70 => "fuel filter",
            80 => "transmission-oil leak",
            90 => "engine-oil leak",
            100 => "pumps",
            110 => "filters",
            120 => "transmission",
            130 => "brakes",
            140 => "suspension system",
            150 => "oil filter",
            1000 => "hull",
            1010 => "airframe",
            1020 => "truck body",
            1030 => "tank body",
            1040 => "trailer body",
            1050 => "turret",
            1500 => "propeller",
            1520 => "filters",
            1540 => "wheels",
            1550 => "tire",
            1560 => "track",
            2000 => "gun elevation drive",
            2010 => "gun stabilization system",
            2020 => "gunner's primary sight (GPS)",
            2030 => "commander's extension to the GPS",
            2040 => "loading mechanism",
            2050 => "gunner's auxiliary sight",
            2060 => "gunner's control panel",
            2070 => "gunner's control assembly handle(s)",
            2090 => "commander's control handles/assembly",
            2100 => "commander's weapon station",
            2110 => "commander's independent thermal viewer (CITV)",
            2120 => "general weapons",
            4000 => "fuel transfer pump",
            4010 => "fuel lines",
            4020 => "gauges",
            4030 => "general fuel system",
            4500 => "electronic warfare systems",
            4600 => "detection systems",
            4610 => "detection systems, radio frequency",
            4620 => "detection systems, microwave",
            4630 => "detection systems, infrared",
            4640 => "detection systems, laser",
            4700 => "range finders",
            4710 => "range-only radar",
            4720 => "laser range finder",
            4800 => "electronic systems",
            4810 => "electronics systems, radio frequency",
            4820 => "electronics systems, microwave",
            4830 => "electronics systems, infrared",
            4840 => "electronics systems, laser",
            5000 => "radios",
            5010 => "communication systems",
            5100 => "intercoms",
            5200 => "encoders",
            5250 => "encryption devices",
            5300 => "decoders",
            5350 => "decryption devices",
            5500 => "computers",
            6000 => "navigation and control systems",
            6500 => "fire control systems",
            8000 => "air supply",
            8010 => "filters",
            8020 => "water supply",
            8030 => "refrigeration system",
            8040 => "chemical, biological, and radiological protection",
            8050 => "water wash down systems",
            8060 => "decontamination systems",
            9000 => "water supply",
            9010 => "cooling system",
            9020 => "winches",
            9030 => "catapults",
            9040 => "cranes",
            9050 => "launchers",
            10000 => "life boats",
            10010 => "landing craft",
            10020 => "ejection seats",
            _ => "Unknown",
        }
    }
}

impl Marshal for RepairCompleteRepair {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.0.to_be_bytes())
    }
}

impl Unmarshal for RepairCompleteRepair {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 2];
        r.read_exact(&mut buf)?;
        Ok(Self(u16::from_be_bytes(buf)))
    }
}

impl PduSize for RepairCompleteRepair {
    fn marshalled_size(&self) -> usize {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = RepairCompleteRepair::NoRepairsPerformed;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 2);
        let decoded = RepairCompleteRepair::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_value_preserved() {
        let original = RepairCompleteRepair(9999);
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        let decoded = RepairCompleteRepair::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
        assert_eq!(decoded.description(), "Unknown");
    }
}
