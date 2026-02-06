use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Torso Styles [UID 636] (SISO-REF-010 uid 636)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TorsoStyles {
    #[default]
    None = 0,
    PlainTShirtShortSleeve = 1,
    PlainTShirtLongSleeve = 2,
    TankTop = 3,
    PoloShirt = 10,
    ButtonUpShirtNoPockets = 11,
    ButtonUpShirtLeftPocket = 12,
    ButtonUpShirtRightPocket = 13,
    ButtonUpShirt2Pockets = 14,
    BusinessSuit = 50,
    Tuxedo = 51,
    MilitaryFatigueUniform = 100,
    MilitaryFatigueUniformWithTacVest = 101,
    MilitaryFlightSuit = 102,
    MilitaryFlightSuitWithSurvivalVest = 103,
    GhillieSuitShirt = 104,
    MilitaryServiceUniform = 110,
    MilitarySurplusUniform = 120,
}

impl TorsoStyles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::PlainTShirtShortSleeve),
            2 => Some(Self::PlainTShirtLongSleeve),
            3 => Some(Self::TankTop),
            10 => Some(Self::PoloShirt),
            11 => Some(Self::ButtonUpShirtNoPockets),
            12 => Some(Self::ButtonUpShirtLeftPocket),
            13 => Some(Self::ButtonUpShirtRightPocket),
            14 => Some(Self::ButtonUpShirt2Pockets),
            50 => Some(Self::BusinessSuit),
            51 => Some(Self::Tuxedo),
            100 => Some(Self::MilitaryFatigueUniform),
            101 => Some(Self::MilitaryFatigueUniformWithTacVest),
            102 => Some(Self::MilitaryFlightSuit),
            103 => Some(Self::MilitaryFlightSuitWithSurvivalVest),
            104 => Some(Self::GhillieSuitShirt),
            110 => Some(Self::MilitaryServiceUniform),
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
            Self::PlainTShirtShortSleeve => "Plain T-Shirt, short sleeve",
            Self::PlainTShirtLongSleeve => "Plain T-Shirt, long sleeve",
            Self::TankTop => "Tank top",
            Self::PoloShirt => "Polo Shirt",
            Self::ButtonUpShirtNoPockets => "Button up shirt, no pockets",
            Self::ButtonUpShirtLeftPocket => "Button up shirt, left pocket",
            Self::ButtonUpShirtRightPocket => "Button up shirt, right pocket",
            Self::ButtonUpShirt2Pockets => "Button up shirt, 2 pockets",
            Self::BusinessSuit => "Business Suit",
            Self::Tuxedo => "Tuxedo",
            Self::MilitaryFatigueUniform => "Military fatigue uniform",
            Self::MilitaryFatigueUniformWithTacVest => "Military fatigue uniform, with tac vest",
            Self::MilitaryFlightSuit => "Military flight suit",
            Self::MilitaryFlightSuitWithSurvivalVest => "Military flight suit, with survival vest",
            Self::GhillieSuitShirt => "Ghillie Suit Shirt",
            Self::MilitaryServiceUniform => "Military service uniform",
            Self::MilitarySurplusUniform => "Military surplus uniform",
        }
    }
}


impl Marshal for TorsoStyles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TorsoStyles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for TorsoStyles {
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
        let original = TorsoStyles::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TorsoStyles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TorsoStyles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TorsoStyles::None);
    }
}
