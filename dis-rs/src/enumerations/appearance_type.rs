use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance Type [UID 141] (SISO-REF-010 uid 141)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceType {
    #[default]
    Other = 0,
    PlatformLand = 1,
    PlatformAir = 2,
    PlatformSurface = 3,
    PlatformSubsurface = 4,
    PlatformSpace = 5,
    Munitions = 6,
    LifeFormsHuman = 7,
    LifeFormsNonHuman = 8,
    Environmental = 9,
    CulturalFeature = 10,
    Supply = 11,
    RadioAppearance = 12,
    Expendable = 13,
    SensorEmitter = 14,
}

impl AppearanceType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::PlatformLand),
            2 => Some(Self::PlatformAir),
            3 => Some(Self::PlatformSurface),
            4 => Some(Self::PlatformSubsurface),
            5 => Some(Self::PlatformSpace),
            6 => Some(Self::Munitions),
            7 => Some(Self::LifeFormsHuman),
            8 => Some(Self::LifeFormsNonHuman),
            9 => Some(Self::Environmental),
            10 => Some(Self::CulturalFeature),
            11 => Some(Self::Supply),
            12 => Some(Self::RadioAppearance),
            13 => Some(Self::Expendable),
            14 => Some(Self::SensorEmitter),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::PlatformLand => "Platform Land",
            Self::PlatformAir => "Platform Air",
            Self::PlatformSurface => "Platform Surface",
            Self::PlatformSubsurface => "Platform Subsurface",
            Self::PlatformSpace => "Platform Space",
            Self::Munitions => "Munitions",
            Self::LifeFormsHuman => "Life Forms - Human",
            Self::LifeFormsNonHuman => "Life Forms - Non-Human",
            Self::Environmental => "Environmental",
            Self::CulturalFeature => "Cultural Feature",
            Self::Supply => "Supply",
            Self::RadioAppearance => "Radio Appearance",
            Self::Expendable => "Expendable",
            Self::SensorEmitter => "Sensor/Emitter",
        }
    }
}


impl Marshal for AppearanceType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for AppearanceType {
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
        let original = AppearanceType::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceType::Other);
    }
}
