use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Air Civilian Lighter than Air, Balloon Subcategories [UID 279] (SISO-REF-010 uid 279)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformAirCivilianLighterThanAirBalloonSubcategories {
    #[default]
    GasFilledFree = 1,
    GasFilledTethered = 2,
    HotAir = 3,
    RoziereBalloon = 4,
    Helikite = 5,
}

impl PlatformAirCivilianLighterThanAirBalloonSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::GasFilledFree),
            2 => Some(Self::GasFilledTethered),
            3 => Some(Self::HotAir),
            4 => Some(Self::RoziereBalloon),
            5 => Some(Self::Helikite),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::GasFilledFree => "Gas-filled, free",
            Self::GasFilledTethered => "Gas-filled, tethered",
            Self::HotAir => "Hot Air",
            Self::RoziereBalloon => "Roziere Balloon",
            Self::Helikite => "Helikite",
        }
    }
}


impl Marshal for PlatformAirCivilianLighterThanAirBalloonSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformAirCivilianLighterThanAirBalloonSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::GasFilledFree))
    }
}

impl PduSize for PlatformAirCivilianLighterThanAirBalloonSubcategories {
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
        let original = PlatformAirCivilianLighterThanAirBalloonSubcategories::GasFilledFree;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = PlatformAirCivilianLighterThanAirBalloonSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformAirCivilianLighterThanAirBalloonSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformAirCivilianLighterThanAirBalloonSubcategories::GasFilledFree);
    }
}
