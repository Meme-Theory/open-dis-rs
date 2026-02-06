use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Capabilities Type [UID 140] (SISO-REF-010 uid 140)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CapabilitiesType {
    #[default]
    Other = 0,
    LandPlatformEntityCapabilities = 1,
    AirPlatformEntityCapabilities = 2,
    SurfacePlatformEntityCapabilities = 3,
    SubsurfacePlatformEntityCapabilities = 4,
    SpacePlatformEntityCapabilities = 5,
    MunitionEntityCapabilities = 6,
    LifeFormsEntityCapabilities = 7,
    EnvironmentalEntityCapabilities = 8,
    CulturalFeatureEntityCapabilities = 9,
    SupplyEntityCapabilities = 10,
    RadioEntityCapabilities = 11,
    ExpendableEntityCapabilities = 12,
    SensorEmitterEntityCapabilities = 13,
}

impl CapabilitiesType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::LandPlatformEntityCapabilities),
            2 => Some(Self::AirPlatformEntityCapabilities),
            3 => Some(Self::SurfacePlatformEntityCapabilities),
            4 => Some(Self::SubsurfacePlatformEntityCapabilities),
            5 => Some(Self::SpacePlatformEntityCapabilities),
            6 => Some(Self::MunitionEntityCapabilities),
            7 => Some(Self::LifeFormsEntityCapabilities),
            8 => Some(Self::EnvironmentalEntityCapabilities),
            9 => Some(Self::CulturalFeatureEntityCapabilities),
            10 => Some(Self::SupplyEntityCapabilities),
            11 => Some(Self::RadioEntityCapabilities),
            12 => Some(Self::ExpendableEntityCapabilities),
            13 => Some(Self::SensorEmitterEntityCapabilities),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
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


impl Marshal for CapabilitiesType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CapabilitiesType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for CapabilitiesType {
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
        let original = CapabilitiesType::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = CapabilitiesType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CapabilitiesType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CapabilitiesType::Other);
    }
}
