use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Sensor/Emitter Category [UID 28] (SISO-REF-010 uid 28)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SensorEmitterCategory {
    #[default]
    Other = 0,
    MultiSpectral = 1,
    RfActive = 2,
    RfPassive = 3,
    Optical = 4,
    ElectroOptical = 5,
    Seismic = 6,
    ChemicalPointDetector = 7,
    ChemicalStandoff = 8,
    Thermal = 9,
    AcousticActive = 10,
    AcousticPassive = 11,
    ContactPressure = 12,
    ElectroMagneticRadiation = 13,
    ParticleRadiation = 14,
    Magnetic = 15,
    Gravitational = 16,
}

impl SensorEmitterCategory {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::MultiSpectral),
            2 => Some(Self::RfActive),
            3 => Some(Self::RfPassive),
            4 => Some(Self::Optical),
            5 => Some(Self::ElectroOptical),
            6 => Some(Self::Seismic),
            7 => Some(Self::ChemicalPointDetector),
            8 => Some(Self::ChemicalStandoff),
            9 => Some(Self::Thermal),
            10 => Some(Self::AcousticActive),
            11 => Some(Self::AcousticPassive),
            12 => Some(Self::ContactPressure),
            13 => Some(Self::ElectroMagneticRadiation),
            14 => Some(Self::ParticleRadiation),
            15 => Some(Self::Magnetic),
            16 => Some(Self::Gravitational),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::MultiSpectral => "Multi-spectral",
            Self::RfActive => "RF Active",
            Self::RfPassive => "RF Passive (intercept and DF)",
            Self::Optical => "Optical (direct viewing with or without optics)",
            Self::ElectroOptical => "Electro-Optical",
            Self::Seismic => "Seismic",
            Self::ChemicalPointDetector => "Chemical, point detector",
            Self::ChemicalStandoff => "Chemical, standoff",
            Self::Thermal => "Thermal (temperature sensing)",
            Self::AcousticActive => "Acoustic, Active",
            Self::AcousticPassive => "Acoustic, Passive",
            Self::ContactPressure => "Contact/Pressure (physical, hydrostatic, barometric)",
            Self::ElectroMagneticRadiation => "Electro-Magnetic Radiation (gamma radiation)",
            Self::ParticleRadiation => "Particle Radiation (Neutrons, alpha, beta particles)",
            Self::Magnetic => "Magnetic",
            Self::Gravitational => "Gravitational",
        }
    }
}


impl Marshal for SensorEmitterCategory {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SensorEmitterCategory {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for SensorEmitterCategory {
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
        let original = SensorEmitterCategory::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SensorEmitterCategory::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SensorEmitterCategory::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SensorEmitterCategory::Other);
    }
}
