use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Subcategory-Equipment Class [UID 473] (SISO-REF-010 uid 473)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSubcategoryEquipmentClass {
    #[default]
    None = 0,
    WeaponNonSpecific = 1,
    AssaultRifles = 5,
    HighPowerRifles = 10,
    SniperRifles = 15,
    AntiMaterielRifle = 17,
    SubMachineGuns = 20,
    ShotGuns = 25,
    GrenadeLaunchers = 30,
    MachineGuns = 35,
    GrenadeLaunchingMachineGun = 40,
    AntiTankRockets = 45,
    AntiTankMissiles = 50,
    AntiTankGuns = 55,
    FlameRockets = 60,
    FlameThrowers = 65,
    RocketLaunchers = 70,
    Mortars = 75,
    HandGuns = 80,
    ManPortableAirDefenseSystem = 85,
    RecoillessRifles = 90,
    DroneGuns = 95,
    EquipmentNonSpecific = 150,
    Sensors = 151,
    SignalSensor = 152,
    Lasers = 153,
    AnimalCompanion = 160,
    PersonalElectronics = 171,
    LogisticsEquipment = 172,
    MedicalEquipment = 173,
    BackpackEquipment = 174,
}

impl LifeFormHumanSubcategoryEquipmentClass {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::WeaponNonSpecific),
            5 => Some(Self::AssaultRifles),
            10 => Some(Self::HighPowerRifles),
            15 => Some(Self::SniperRifles),
            17 => Some(Self::AntiMaterielRifle),
            20 => Some(Self::SubMachineGuns),
            25 => Some(Self::ShotGuns),
            30 => Some(Self::GrenadeLaunchers),
            35 => Some(Self::MachineGuns),
            40 => Some(Self::GrenadeLaunchingMachineGun),
            45 => Some(Self::AntiTankRockets),
            50 => Some(Self::AntiTankMissiles),
            55 => Some(Self::AntiTankGuns),
            60 => Some(Self::FlameRockets),
            65 => Some(Self::FlameThrowers),
            70 => Some(Self::RocketLaunchers),
            75 => Some(Self::Mortars),
            80 => Some(Self::HandGuns),
            85 => Some(Self::ManPortableAirDefenseSystem),
            90 => Some(Self::RecoillessRifles),
            95 => Some(Self::DroneGuns),
            150 => Some(Self::EquipmentNonSpecific),
            151 => Some(Self::Sensors),
            152 => Some(Self::SignalSensor),
            153 => Some(Self::Lasers),
            160 => Some(Self::AnimalCompanion),
            171 => Some(Self::PersonalElectronics),
            172 => Some(Self::LogisticsEquipment),
            173 => Some(Self::MedicalEquipment),
            174 => Some(Self::BackpackEquipment),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::WeaponNonSpecific => "Weapon, Non-specific",
            Self::AssaultRifles => "Assault Rifles",
            Self::HighPowerRifles => "High Power Rifles",
            Self::SniperRifles => "Sniper Rifles",
            Self::AntiMaterielRifle => "Anti-Materiel Rifle (AMR)",
            Self::SubMachineGuns => "Sub Machine Guns",
            Self::ShotGuns => "Shot Guns",
            Self::GrenadeLaunchers => "Grenade Launchers",
            Self::MachineGuns => "Machine Guns",
            Self::GrenadeLaunchingMachineGun => "Grenade Launching Machine Gun",
            Self::AntiTankRockets => "Anti-Tank Rockets",
            Self::AntiTankMissiles => "Anti-Tank Missiles",
            Self::AntiTankGuns => "Anti-Tank Guns",
            Self::FlameRockets => "Flame Rockets",
            Self::FlameThrowers => "Flame Throwers",
            Self::RocketLaunchers => "Rocket Launchers",
            Self::Mortars => "Mortars",
            Self::HandGuns => "Hand Guns",
            Self::ManPortableAirDefenseSystem => "Man-Portable Air Defense System (MANPADS)",
            Self::RecoillessRifles => "Recoilless Rifles",
            Self::DroneGuns => "Drone Guns",
            Self::EquipmentNonSpecific => "Equipment, Non-specific",
            Self::Sensors => "Sensors",
            Self::SignalSensor => "Signal Sensor",
            Self::Lasers => "Lasers",
            Self::AnimalCompanion => "Animal Companion",
            Self::PersonalElectronics => "Personal Electronics",
            Self::LogisticsEquipment => "Logistics Equipment",
            Self::MedicalEquipment => "Medical Equipment",
            Self::BackpackEquipment => "Backpack Equipment",
        }
    }
}


impl Marshal for LifeFormHumanSubcategoryEquipmentClass {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSubcategoryEquipmentClass {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for LifeFormHumanSubcategoryEquipmentClass {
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
        let original = LifeFormHumanSubcategoryEquipmentClass::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSubcategoryEquipmentClass::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSubcategoryEquipmentClass::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSubcategoryEquipmentClass::None);
    }
}
