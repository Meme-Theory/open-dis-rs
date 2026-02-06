use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Hat Styles [UID 635] (SISO-REF-010 uid 635)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum HatStyles {
    #[default]
    None = 0,
    BaseballCap = 1,
    CowboyHat = 2,
    GolfHat = 3,
    Beanie = 4,
    Balaclava = 5,
    Turban = 6,
    BoonieCap = 7,
    AsianConicalHat = 8,
    MotorcycleHelmetNoFaceCover = 50,
    MotorcycleHelmetWithFaceCover = 51,
    Headset = 60,
    HeadsetWithBoomMic = 61,
    CombatHelmetNoEarCoverage = 100,
    CombatHelmetWithEarCoverage = 101,
    CombatHelmetNoEarCoverageWithNvg = 102,
    CombatHelmetWithEarCoverageWithNvg = 103,
    GhillieSuitHat = 104,
    PilotHelmetNoFaceCover = 110,
    PilotHelmetWithEyeVisor = 111,
    PilotHelmetWithEyeVisorAndOxygenMask = 112,
}

impl HatStyles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::BaseballCap),
            2 => Some(Self::CowboyHat),
            3 => Some(Self::GolfHat),
            4 => Some(Self::Beanie),
            5 => Some(Self::Balaclava),
            6 => Some(Self::Turban),
            7 => Some(Self::BoonieCap),
            8 => Some(Self::AsianConicalHat),
            50 => Some(Self::MotorcycleHelmetNoFaceCover),
            51 => Some(Self::MotorcycleHelmetWithFaceCover),
            60 => Some(Self::Headset),
            61 => Some(Self::HeadsetWithBoomMic),
            100 => Some(Self::CombatHelmetNoEarCoverage),
            101 => Some(Self::CombatHelmetWithEarCoverage),
            102 => Some(Self::CombatHelmetNoEarCoverageWithNvg),
            103 => Some(Self::CombatHelmetWithEarCoverageWithNvg),
            104 => Some(Self::GhillieSuitHat),
            110 => Some(Self::PilotHelmetNoFaceCover),
            111 => Some(Self::PilotHelmetWithEyeVisor),
            112 => Some(Self::PilotHelmetWithEyeVisorAndOxygenMask),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::BaseballCap => "Baseball Cap",
            Self::CowboyHat => "Cowboy Hat",
            Self::GolfHat => "Golf Hat",
            Self::Beanie => "Beanie",
            Self::Balaclava => "Balaclava",
            Self::Turban => "Turban",
            Self::BoonieCap => "Boonie Cap",
            Self::AsianConicalHat => "Asian Conical Hat",
            Self::MotorcycleHelmetNoFaceCover => "Motorcycle helmet, no face cover",
            Self::MotorcycleHelmetWithFaceCover => "Motorcycle helmet, with face cover",
            Self::Headset => "Headset",
            Self::HeadsetWithBoomMic => "Headset with boom mic",
            Self::CombatHelmetNoEarCoverage => "Combat helmet, no ear coverage",
            Self::CombatHelmetWithEarCoverage => "Combat helmet, with ear coverage",
            Self::CombatHelmetNoEarCoverageWithNvg => "Combat helmet, no ear coverage, with NVG",
            Self::CombatHelmetWithEarCoverageWithNvg => "Combat helmet, with ear coverage, with NVG",
            Self::GhillieSuitHat => "Ghillie Suit Hat",
            Self::PilotHelmetNoFaceCover => "Pilot helmet, no face cover",
            Self::PilotHelmetWithEyeVisor => "Pilot helmet, with eye visor",
            Self::PilotHelmetWithEyeVisorAndOxygenMask => "Pilot helmet, with eye visor and oxygen mask",
        }
    }
}


impl Marshal for HatStyles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for HatStyles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for HatStyles {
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
        let original = HatStyles::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = HatStyles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = HatStyles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, HatStyles::None);
    }
}
