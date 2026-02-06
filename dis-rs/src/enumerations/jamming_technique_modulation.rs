use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Jamming Technique - Modulation [UID 722] (SISO-REF-010 uid 722)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum JammingTechniqueModulation {
    #[default]
    ModulationNotSpecified = 0,
    NoModulation = 10,
    FrequencyModulation = 20,
    PhaseModulation = 30,
    TimeModulation = 40,
    AmplitudeModulation = 50,
    PolarizationModulation = 60,
}

impl JammingTechniqueModulation {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::ModulationNotSpecified),
            10 => Some(Self::NoModulation),
            20 => Some(Self::FrequencyModulation),
            30 => Some(Self::PhaseModulation),
            40 => Some(Self::TimeModulation),
            50 => Some(Self::AmplitudeModulation),
            60 => Some(Self::PolarizationModulation),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::ModulationNotSpecified => "Modulation Not Specified",
            Self::NoModulation => "No Modulation",
            Self::FrequencyModulation => "Frequency Modulation",
            Self::PhaseModulation => "Phase Modulation",
            Self::TimeModulation => "Time Modulation",
            Self::AmplitudeModulation => "Amplitude Modulation",
            Self::PolarizationModulation => "Polarization Modulation",
        }
    }
}


impl Marshal for JammingTechniqueModulation {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for JammingTechniqueModulation {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::ModulationNotSpecified))
    }
}

impl PduSize for JammingTechniqueModulation {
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
        let original = JammingTechniqueModulation::ModulationNotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = JammingTechniqueModulation::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = JammingTechniqueModulation::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, JammingTechniqueModulation::ModulationNotSpecified);
    }
}
