use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IsPartOf-Nature [UID 210] (SISO-REF-010 uid 210)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IsPartOfNature {
    #[default]
    Other = 0,
    HostFireableMunition = 1,
    MunitionCarriedAsCargo = 2,
    FuelCarriedAsCargo = 3,
    GunmountAttachedToHost = 4,
    ComputerGeneratedForcesCarriedAsCargo = 5,
    VehicleCarriedAsCargo = 6,
    EmitterMountedOnHost = 7,
    MobileCommandAndControlEntityCarriedAboardHost = 8,
    EntityStationedAtPositionWithRespectToHost = 9,
    TeamMemberInFormationWith = 10,
}

impl IsPartOfNature {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::HostFireableMunition),
            2 => Some(Self::MunitionCarriedAsCargo),
            3 => Some(Self::FuelCarriedAsCargo),
            4 => Some(Self::GunmountAttachedToHost),
            5 => Some(Self::ComputerGeneratedForcesCarriedAsCargo),
            6 => Some(Self::VehicleCarriedAsCargo),
            7 => Some(Self::EmitterMountedOnHost),
            8 => Some(Self::MobileCommandAndControlEntityCarriedAboardHost),
            9 => Some(Self::EntityStationedAtPositionWithRespectToHost),
            10 => Some(Self::TeamMemberInFormationWith),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::HostFireableMunition => "Host-fireable munition",
            Self::MunitionCarriedAsCargo => "Munition carried as cargo",
            Self::FuelCarriedAsCargo => "Fuel carried as cargo",
            Self::GunmountAttachedToHost => "Gunmount attached to host",
            Self::ComputerGeneratedForcesCarriedAsCargo => "Computer generated forces carried as cargo",
            Self::VehicleCarriedAsCargo => "Vehicle carried as cargo",
            Self::EmitterMountedOnHost => "Emitter mounted on host",
            Self::MobileCommandAndControlEntityCarriedAboardHost => "Mobile command and control entity carried aboard host",
            Self::EntityStationedAtPositionWithRespectToHost => "Entity stationed at position with respect to host",
            Self::TeamMemberInFormationWith => "Team member in formation with",
        }
    }
}


impl Marshal for IsPartOfNature {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IsPartOfNature {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for IsPartOfNature {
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
        let original = IsPartOfNature::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IsPartOfNature::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IsPartOfNature::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IsPartOfNature::Other);
    }
}
