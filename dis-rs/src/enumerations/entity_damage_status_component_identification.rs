use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Entity Damage Status-Component Identification [UID 314] (SISO-REF-010 uid 314)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EntityDamageStatusComponentIdentification {
    #[default]
    EntityCenter = 0,
    EntityStructure = 1,
    ControlSystem = 2,
    ControlSurface = 3,
    EnginePropulsionSystem = 4,
    CrewMember = 5,
    Fuse = 6,
    AcquisitionSensor = 7,
    TrackingSensor = 8,
    FuelTankSolidRocketMotor = 9,
}

impl EntityDamageStatusComponentIdentification {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::EntityCenter),
            1 => Some(Self::EntityStructure),
            2 => Some(Self::ControlSystem),
            3 => Some(Self::ControlSurface),
            4 => Some(Self::EnginePropulsionSystem),
            5 => Some(Self::CrewMember),
            6 => Some(Self::Fuse),
            7 => Some(Self::AcquisitionSensor),
            8 => Some(Self::TrackingSensor),
            9 => Some(Self::FuelTankSolidRocketMotor),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::EntityCenter => "Entity Center (No Specific Component)",
            Self::EntityStructure => "Entity Structure",
            Self::ControlSystem => "Control System",
            Self::ControlSurface => "Control Surface",
            Self::EnginePropulsionSystem => "Engine / Propulsion System",
            Self::CrewMember => "Crew Member",
            Self::Fuse => "Fuse",
            Self::AcquisitionSensor => "Acquisition Sensor",
            Self::TrackingSensor => "Tracking Sensor",
            Self::FuelTankSolidRocketMotor => "Fuel Tank / Solid Rocket Motor",
        }
    }
}


impl Marshal for EntityDamageStatusComponentIdentification {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EntityDamageStatusComponentIdentification {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::EntityCenter))
    }
}

impl PduSize for EntityDamageStatusComponentIdentification {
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
        let original = EntityDamageStatusComponentIdentification::EntityCenter;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EntityDamageStatusComponentIdentification::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EntityDamageStatusComponentIdentification::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EntityDamageStatusComponentIdentification::EntityCenter);
    }
}
