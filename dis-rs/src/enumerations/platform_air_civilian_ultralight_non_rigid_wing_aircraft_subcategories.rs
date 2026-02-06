use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Air Civilian Ultralight Non-rigid Wing Aircraft Subcategories [UID 274] (SISO-REF-010 uid 274)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformAirCivilianUltralightNonRigidWingAircraftSubcategories {
    #[default]
    HangGliderUnpowered = 1,
    HangGliderPowered = 2,
    ParagliderUnpowered = 3,
    ParagliderPowered = 4,
    PoweredParachute = 5,
}

impl PlatformAirCivilianUltralightNonRigidWingAircraftSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::HangGliderUnpowered),
            2 => Some(Self::HangGliderPowered),
            3 => Some(Self::ParagliderUnpowered),
            4 => Some(Self::ParagliderPowered),
            5 => Some(Self::PoweredParachute),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::HangGliderUnpowered => "Hang Glider, Unpowered",
            Self::HangGliderPowered => "Hang Glider, Powered",
            Self::ParagliderUnpowered => "Paraglider, Unpowered",
            Self::ParagliderPowered => "Paraglider, Powered",
            Self::PoweredParachute => "Powered Parachute",
        }
    }
}


impl Marshal for PlatformAirCivilianUltralightNonRigidWingAircraftSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformAirCivilianUltralightNonRigidWingAircraftSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::HangGliderUnpowered))
    }
}

impl PduSize for PlatformAirCivilianUltralightNonRigidWingAircraftSubcategories {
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
        let original = PlatformAirCivilianUltralightNonRigidWingAircraftSubcategories::HangGliderUnpowered;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = PlatformAirCivilianUltralightNonRigidWingAircraftSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformAirCivilianUltralightNonRigidWingAircraftSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformAirCivilianUltralightNonRigidWingAircraftSubcategories::HangGliderUnpowered);
    }
}
