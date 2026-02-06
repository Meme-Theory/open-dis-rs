use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Class 7 Supply Category - Major Items [UID 607] (SISO-REF-010 uid 607)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Class7SupplyCategoryMajorItems {
    #[default]
    Other = 1,
    AAir = 2,
    BGroundSupportMateriel = 3,
    DAdminVehicles = 4,
    GElectronics = 5,
    JRacksAdaptorsPylons = 6,
    KTacticalVehicles = 7,
    LMissiles = 8,
    MWeapons = 9,
    NSpecialWeapons = 10,
    XAircraftEngines = 11,
    DropTank = 20,
    ConformalFuelTank = 21,
    LuggagePod = 22,
    EcmPod = 23,
    ParaDrogue = 24,
    TargetingPod = 25,
    Fairing = 26,
    AirRefuellingPod = 27,
    HeavyAirdrop = 28,
    ContainerDeliverySystem = 29,
    RocketPodLauncher = 30,
    TacticalPod = 31,
    ReccePod = 32,
    FlirPod = 33,
}

impl Class7SupplyCategoryMajorItems {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Other),
            2 => Some(Self::AAir),
            3 => Some(Self::BGroundSupportMateriel),
            4 => Some(Self::DAdminVehicles),
            5 => Some(Self::GElectronics),
            6 => Some(Self::JRacksAdaptorsPylons),
            7 => Some(Self::KTacticalVehicles),
            8 => Some(Self::LMissiles),
            9 => Some(Self::MWeapons),
            10 => Some(Self::NSpecialWeapons),
            11 => Some(Self::XAircraftEngines),
            20 => Some(Self::DropTank),
            21 => Some(Self::ConformalFuelTank),
            22 => Some(Self::LuggagePod),
            23 => Some(Self::EcmPod),
            24 => Some(Self::ParaDrogue),
            25 => Some(Self::TargetingPod),
            26 => Some(Self::Fairing),
            27 => Some(Self::AirRefuellingPod),
            28 => Some(Self::HeavyAirdrop),
            29 => Some(Self::ContainerDeliverySystem),
            30 => Some(Self::RocketPodLauncher),
            31 => Some(Self::TacticalPod),
            32 => Some(Self::ReccePod),
            33 => Some(Self::FlirPod),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::AAir => "A - Air (Not used, as described in Air Domain)",
            Self::BGroundSupportMateriel => "B - Ground Support Materiel",
            Self::DAdminVehicles => "D - Admin Vehicles (Not used, as described in Land Domain)",
            Self::GElectronics => "G - Electronics",
            Self::JRacksAdaptorsPylons => "J - Racks, Adaptors, Pylons",
            Self::KTacticalVehicles => "K - Tactical Vehicles (Not used, as described in Land Domain)",
            Self::LMissiles => "L - Missiles (Not used, as described in Munition Domain)",
            Self::MWeapons => "M - Weapons",
            Self::NSpecialWeapons => "N - Special Weapons",
            Self::XAircraftEngines => "X - Aircraft Engines",
            Self::DropTank => "Drop Tank",
            Self::ConformalFuelTank => "Conformal Fuel Tank",
            Self::LuggagePod => "Luggage Pod",
            Self::EcmPod => "ECM Pod",
            Self::ParaDrogue => "Para-Drogue",
            Self::TargetingPod => "Targeting Pod",
            Self::Fairing => "Fairing",
            Self::AirRefuellingPod => "Air Refuelling Pod",
            Self::HeavyAirdrop => "Heavy Airdrop",
            Self::ContainerDeliverySystem => "Container Delivery System (CDS) Airdrop",
            Self::RocketPodLauncher => "Rocket Pod/Launcher",
            Self::TacticalPod => "Tactical Pod",
            Self::ReccePod => "RECCE pod",
            Self::FlirPod => "FLIR pod",
        }
    }
}


impl Marshal for Class7SupplyCategoryMajorItems {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Class7SupplyCategoryMajorItems {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for Class7SupplyCategoryMajorItems {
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
        let original = Class7SupplyCategoryMajorItems::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = Class7SupplyCategoryMajorItems::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Class7SupplyCategoryMajorItems::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Class7SupplyCategoryMajorItems::Other);
    }
}
