use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Entity Capabilities [UID 55] (SISO-REF-010 uid 55)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EntityCapabilities {
    #[default]
    LandPlatformEntityCapabilities = 0,
    AirPlatformEntityCapabilities = 1,
    SurfacePlatformEntityCapabilities = 2,
    SubsurfacePlatformEntityCapabilities = 3,
    SpacePlatformEntityCapabilities = 4,
    MunitionEntityCapabilities = 5,
    LifeFormsEntityCapabilities = 6,
    EnvironmentalEntityCapabilities = 7,
    CulturalFeatureEntityCapabilities = 8,
    SupplyEntityCapabilities = 9,
    RadioEntityCapabilities = 10,
    ExpendableEntityCapabilities = 11,
    SensorEmitterEntityCapabilities = 12,
}

impl EntityCapabilities {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::LandPlatformEntityCapabilities),
            1 => Some(Self::AirPlatformEntityCapabilities),
            2 => Some(Self::SurfacePlatformEntityCapabilities),
            3 => Some(Self::SubsurfacePlatformEntityCapabilities),
            4 => Some(Self::SpacePlatformEntityCapabilities),
            5 => Some(Self::MunitionEntityCapabilities),
            6 => Some(Self::LifeFormsEntityCapabilities),
            7 => Some(Self::EnvironmentalEntityCapabilities),
            8 => Some(Self::CulturalFeatureEntityCapabilities),
            9 => Some(Self::SupplyEntityCapabilities),
            10 => Some(Self::RadioEntityCapabilities),
            11 => Some(Self::ExpendableEntityCapabilities),
            12 => Some(Self::SensorEmitterEntityCapabilities),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::LandPlatformEntityCapabilities => "Land Platform Entity Capabilities",
            Self::AirPlatformEntityCapabilities => "Air Platform Entity Capabilities",
            Self::SurfacePlatformEntityCapabilities => "Surface Platform Entity Capabilities",
            Self::SubsurfacePlatformEntityCapabilities => "Subsurface Platform Entity Capabilities",
            Self::SpacePlatformEntityCapabilities => "Space Platform Entity Capabilities",
            Self::MunitionEntityCapabilities => "Munition Entity Capabilities",
            Self::LifeFormsEntityCapabilities => "Life Forms Entity Capabilities",
            Self::EnvironmentalEntityCapabilities => "Environmental Entity Capabilities",
            Self::CulturalFeatureEntityCapabilities => "Cultural Feature Entity Capabilities",
            Self::SupplyEntityCapabilities => "Supply Entity Capabilities",
            Self::RadioEntityCapabilities => "Radio Entity Capabilities",
            Self::ExpendableEntityCapabilities => "Expendable Entity Capabilities",
            Self::SensorEmitterEntityCapabilities => "Sensor/Emitter Entity Capabilities",
        }
    }
}


impl Marshal for EntityCapabilities {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EntityCapabilities {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::LandPlatformEntityCapabilities))
    }
}

impl PduSize for EntityCapabilities {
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
        let original = EntityCapabilities::LandPlatformEntityCapabilities;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EntityCapabilities::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EntityCapabilities::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EntityCapabilities::LandPlatformEntityCapabilities);
    }
}
