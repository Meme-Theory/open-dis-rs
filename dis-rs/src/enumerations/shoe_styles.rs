use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Shoe Styles [UID 638] (SISO-REF-010 uid 638)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ShoeStyles {
    #[default]
    None = 0,
    Sandals = 1,
    TennisShoes = 2,
    WorkBoots = 3,
    CowboyBoots = 4,
    HighHeels = 50,
    DressShoes = 51,
    CombatBoots = 100,
    MilitarySurplusCombatBoots = 110,
}

impl ShoeStyles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::Sandals),
            2 => Some(Self::TennisShoes),
            3 => Some(Self::WorkBoots),
            4 => Some(Self::CowboyBoots),
            50 => Some(Self::HighHeels),
            51 => Some(Self::DressShoes),
            100 => Some(Self::CombatBoots),
            110 => Some(Self::MilitarySurplusCombatBoots),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Sandals => "Sandals",
            Self::TennisShoes => "Tennis Shoes",
            Self::WorkBoots => "Work Boots",
            Self::CowboyBoots => "Cowboy Boots",
            Self::HighHeels => "High Heels",
            Self::DressShoes => "Dress Shoes",
            Self::CombatBoots => "Combat boots",
            Self::MilitarySurplusCombatBoots => "Military surplus combat boots",
        }
    }
}


impl Marshal for ShoeStyles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ShoeStyles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for ShoeStyles {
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
        let original = ShoeStyles::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ShoeStyles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ShoeStyles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ShoeStyles::None);
    }
}
