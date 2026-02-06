use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Repair Groups [UID 272] (SISO-REF-010 uid 272)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum RepairGroups {
    #[default]
    GeneralRepairCodes = 0,
    DriveTrain = 1,
    HullAirframeBody = 2,
    InterfacesWithEnvironment = 3,
    Weapons = 4,
    FuelSystems = 5,
    Electronics = 6,
    LifeSupportSystems = 7,
    HydraulicSystemsAndActuators = 8,
    AuxiliaryCraft = 9,
}

impl RepairGroups {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::GeneralRepairCodes),
            1 => Some(Self::DriveTrain),
            2 => Some(Self::HullAirframeBody),
            3 => Some(Self::InterfacesWithEnvironment),
            4 => Some(Self::Weapons),
            5 => Some(Self::FuelSystems),
            6 => Some(Self::Electronics),
            7 => Some(Self::LifeSupportSystems),
            8 => Some(Self::HydraulicSystemsAndActuators),
            9 => Some(Self::AuxiliaryCraft),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::GeneralRepairCodes => "General Repair Codes",
            Self::DriveTrain => "Drive Train",
            Self::HullAirframeBody => "Hull/Airframe/Body",
            Self::InterfacesWithEnvironment => "Interfaces with Environment",
            Self::Weapons => "Weapons",
            Self::FuelSystems => "Fuel Systems",
            Self::Electronics => "Electronics",
            Self::LifeSupportSystems => "Life Support Systems",
            Self::HydraulicSystemsAndActuators => "Hydraulic Systems and Actuators",
            Self::AuxiliaryCraft => "Auxiliary Craft",
        }
    }
}


impl Marshal for RepairGroups {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for RepairGroups {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::GeneralRepairCodes))
    }
}

impl PduSize for RepairGroups {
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
        let original = RepairGroups::GeneralRepairCodes;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = RepairGroups::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = RepairGroups::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, RepairGroups::GeneralRepairCodes);
    }
}
