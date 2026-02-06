use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Hand Styles [UID 639] (SISO-REF-010 uid 639)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum HandStyles {
    #[default]
    None = 0,
    ClothGloves = 1,
    LeatherWorkGloves = 2,
    LeatherWeldingGloves = 3,
    DrivingGloves = 4,
    CombatGloves = 100,
}

impl HandStyles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::ClothGloves),
            2 => Some(Self::LeatherWorkGloves),
            3 => Some(Self::LeatherWeldingGloves),
            4 => Some(Self::DrivingGloves),
            100 => Some(Self::CombatGloves),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::ClothGloves => "Cloth Gloves",
            Self::LeatherWorkGloves => "Leather Work Gloves",
            Self::LeatherWeldingGloves => "Leather Welding Gloves",
            Self::DrivingGloves => "Driving Gloves",
            Self::CombatGloves => "Combat Gloves",
        }
    }
}


impl Marshal for HandStyles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for HandStyles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for HandStyles {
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
        let original = HandStyles::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = HandStyles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = HandStyles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, HandStyles::None);
    }
}
