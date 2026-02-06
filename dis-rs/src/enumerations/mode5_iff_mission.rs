use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Mode 5 IFF Mission [UID 346] (SISO-REF-010 uid 346)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Mode5IffMission {
    #[default]
    NoStatement = 0,
    SurveillanceShorad = 1,
    ShoradAssociatedWithAWeaponsSystem = 2,
    WeaponSystem = 3,
    AirborneAndSurface = 4,
    AirborneAndSurface2 = 5,
    GroundToGround = 6,
}

impl Mode5IffMission {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::SurveillanceShorad),
            2 => Some(Self::ShoradAssociatedWithAWeaponsSystem),
            3 => Some(Self::WeaponSystem),
            4 => Some(Self::AirborneAndSurface),
            5 => Some(Self::AirborneAndSurface2),
            6 => Some(Self::GroundToGround),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::SurveillanceShorad => "Surveillance SHORAD",
            Self::ShoradAssociatedWithAWeaponsSystem => "SHORAD associated with a Weapons System",
            Self::WeaponSystem => "Weapon System",
            Self::AirborneAndSurface => "Airborne and Surface (Ship) Surveillance Platforms",
            Self::AirborneAndSurface2 => "Airborne and Surface (Ship) Weapons Platforms",
            Self::GroundToGround => "Ground-to-Ground",
        }
    }
}


impl Marshal for Mode5IffMission {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Mode5IffMission {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for Mode5IffMission {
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
        let original = Mode5IffMission::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Mode5IffMission::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Mode5IffMission::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Mode5IffMission::NoStatement);
    }
}
