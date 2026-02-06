use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Surface Condition Type [UID 667] (SISO-REF-010 uid 667)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SurfaceConditionType {
    #[default]
    Dry = 0,
    Dry2 = 1,
    Wet = 2,
    Slush = 3,
    Ice = 4,
    Snow = 5,
    Dirt = 6,
    Mud = 7,
    Sand = 8,
    GravelSmallRock = 9,
    MediumRocks = 10,
    LargeRocks = 11,
}

impl SurfaceConditionType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Dry),
            1 => Some(Self::Dry2),
            2 => Some(Self::Wet),
            3 => Some(Self::Slush),
            4 => Some(Self::Ice),
            5 => Some(Self::Snow),
            6 => Some(Self::Dirt),
            7 => Some(Self::Mud),
            8 => Some(Self::Sand),
            9 => Some(Self::GravelSmallRock),
            10 => Some(Self::MediumRocks),
            11 => Some(Self::LargeRocks),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Dry => "Dry (Other Values set by IG)",
            Self::Dry2 => "Dry",
            Self::Wet => "Wet",
            Self::Slush => "Slush",
            Self::Ice => "Ice",
            Self::Snow => "Snow",
            Self::Dirt => "Dirt",
            Self::Mud => "Mud",
            Self::Sand => "Sand",
            Self::GravelSmallRock => "Gravel - Small Rock",
            Self::MediumRocks => "Medium Rocks",
            Self::LargeRocks => "Large Rocks",
        }
    }
}


impl Marshal for SurfaceConditionType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SurfaceConditionType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Dry))
    }
}

impl PduSize for SurfaceConditionType {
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
        let original = SurfaceConditionType::Dry;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SurfaceConditionType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SurfaceConditionType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SurfaceConditionType::Dry);
    }
}
