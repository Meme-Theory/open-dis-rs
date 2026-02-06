use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Leg Styles [UID 637] (SISO-REF-010 uid 637)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LegStyles {
    #[default]
    None = 0,
    BlueJeans = 1,
    Khakis = 2,
    ShortsMidThighLength = 3,
    ShortsKneeLength = 4,
    ShortsBelowKneeLength = 5,
    Slacks = 50,
    MilitaryFatigueUniform = 100,
    MilitaryServiceUniform = 101,
    MilitaryFlightSuit = 102,
    GhillieSuitPants = 104,
    MilitaryServiceUniform2 = 110,
    MilitarySurplusUniform = 120,
}

impl LegStyles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::BlueJeans),
            2 => Some(Self::Khakis),
            3 => Some(Self::ShortsMidThighLength),
            4 => Some(Self::ShortsKneeLength),
            5 => Some(Self::ShortsBelowKneeLength),
            50 => Some(Self::Slacks),
            100 => Some(Self::MilitaryFatigueUniform),
            101 => Some(Self::MilitaryServiceUniform),
            102 => Some(Self::MilitaryFlightSuit),
            104 => Some(Self::GhillieSuitPants),
            110 => Some(Self::MilitaryServiceUniform2),
            120 => Some(Self::MilitarySurplusUniform),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::BlueJeans => "Blue Jeans",
            Self::Khakis => "Khakis",
            Self::ShortsMidThighLength => "Shorts, mid-thigh length",
            Self::ShortsKneeLength => "Shorts, knee length",
            Self::ShortsBelowKneeLength => "Shorts, below knee length",
            Self::Slacks => "Slacks",
            Self::MilitaryFatigueUniform => "Military fatigue uniform",
            Self::MilitaryServiceUniform => "Military service uniform",
            Self::MilitaryFlightSuit => "Military flight suit",
            Self::GhillieSuitPants => "Ghillie Suit Pants",
            Self::MilitaryServiceUniform2 => "Military service uniform",
            Self::MilitarySurplusUniform => "Military surplus uniform",
        }
    }
}


impl Marshal for LegStyles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LegStyles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for LegStyles {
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
        let original = LegStyles::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LegStyles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LegStyles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LegStyles::None);
    }
}
