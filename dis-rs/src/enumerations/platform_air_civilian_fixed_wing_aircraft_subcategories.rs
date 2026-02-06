use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Air Civilian Fixed Wing Aircraft Subcategories [UID 277] (SISO-REF-010 uid 277)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformAirCivilianFixedWingAircraftSubcategories {
    #[default]
    SinglePistonEngine = 11,
    TwinPistonEngine = 12,
    SingleEngineTurboprop = 21,
    TwinEngineTurboprop = 22,
    FourEngineTurboprop = 24,
    TwinJet = 32,
    TriJet = 33,
    FourEngineJet = 34,
    TwinEngineTiltRotor = 40,
    TriEngineTiltRotor = 41,
    FourEngineTiltRotor = 42,
    SixEngineTiltRotor = 43,
}

impl PlatformAirCivilianFixedWingAircraftSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            11 => Some(Self::SinglePistonEngine),
            12 => Some(Self::TwinPistonEngine),
            21 => Some(Self::SingleEngineTurboprop),
            22 => Some(Self::TwinEngineTurboprop),
            24 => Some(Self::FourEngineTurboprop),
            32 => Some(Self::TwinJet),
            33 => Some(Self::TriJet),
            34 => Some(Self::FourEngineJet),
            40 => Some(Self::TwinEngineTiltRotor),
            41 => Some(Self::TriEngineTiltRotor),
            42 => Some(Self::FourEngineTiltRotor),
            43 => Some(Self::SixEngineTiltRotor),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SinglePistonEngine => "Single Piston Engine",
            Self::TwinPistonEngine => "Twin Piston Engine",
            Self::SingleEngineTurboprop => "Single Engine Turboprop",
            Self::TwinEngineTurboprop => "Twin Engine Turboprop",
            Self::FourEngineTurboprop => "Four Engine Turboprop",
            Self::TwinJet => "Twin Jet",
            Self::TriJet => "Tri Jet",
            Self::FourEngineJet => "Four Engine Jet",
            Self::TwinEngineTiltRotor => "Twin Engine Tilt-Rotor",
            Self::TriEngineTiltRotor => "Tri Engine Tilt-Rotor",
            Self::FourEngineTiltRotor => "Four Engine Tilt-Rotor",
            Self::SixEngineTiltRotor => "Six Engine Tilt-Rotor",
        }
    }
}


impl Marshal for PlatformAirCivilianFixedWingAircraftSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformAirCivilianFixedWingAircraftSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::SinglePistonEngine))
    }
}

impl PduSize for PlatformAirCivilianFixedWingAircraftSubcategories {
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
        let original = PlatformAirCivilianFixedWingAircraftSubcategories::SinglePistonEngine;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [11]);
        let decoded = PlatformAirCivilianFixedWingAircraftSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformAirCivilianFixedWingAircraftSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformAirCivilianFixedWingAircraftSubcategories::SinglePistonEngine);
    }
}
