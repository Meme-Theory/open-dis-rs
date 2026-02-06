use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Air Civilian Helicopter Subcategories [UID 278] (SISO-REF-010 uid 278)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformAirCivilianHelicopterSubcategories {
    #[default]
    SingleRotorPistonEngine = 11,
    SingleRotorTurboshaftEngineConventionalTailRotor = 12,
    SingleRotorTurboshaftEngineShroudedTailRotor = 13,
    SingleRotorTurboshaftEngineNoTailRotor = 14,
    TandemRotor = 21,
    CoaxialRotor = 22,
    IntermeshingRotor = 23,
}

impl PlatformAirCivilianHelicopterSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            11 => Some(Self::SingleRotorPistonEngine),
            12 => Some(Self::SingleRotorTurboshaftEngineConventionalTailRotor),
            13 => Some(Self::SingleRotorTurboshaftEngineShroudedTailRotor),
            14 => Some(Self::SingleRotorTurboshaftEngineNoTailRotor),
            21 => Some(Self::TandemRotor),
            22 => Some(Self::CoaxialRotor),
            23 => Some(Self::IntermeshingRotor),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SingleRotorPistonEngine => "Single Rotor, Piston Engine",
            Self::SingleRotorTurboshaftEngineConventionalTailRotor => "Single Rotor, Turboshaft Engine, Conventional Tail Rotor",
            Self::SingleRotorTurboshaftEngineShroudedTailRotor => "Single Rotor, Turboshaft Engine, Shrouded Tail Rotor",
            Self::SingleRotorTurboshaftEngineNoTailRotor => "Single Rotor, Turboshaft Engine, No Tail Rotor",
            Self::TandemRotor => "Tandem Rotor",
            Self::CoaxialRotor => "Coaxial Rotor",
            Self::IntermeshingRotor => "Intermeshing Rotor",
        }
    }
}


impl Marshal for PlatformAirCivilianHelicopterSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformAirCivilianHelicopterSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::SingleRotorPistonEngine))
    }
}

impl PduSize for PlatformAirCivilianHelicopterSubcategories {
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
        let original = PlatformAirCivilianHelicopterSubcategories::SingleRotorPistonEngine;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [11]);
        let decoded = PlatformAirCivilianHelicopterSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformAirCivilianHelicopterSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformAirCivilianHelicopterSubcategories::SingleRotorPistonEngine);
    }
}
