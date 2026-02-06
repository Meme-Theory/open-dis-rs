use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Variants for Air Category 200 - Bird [UID 136] (SISO-REF-010 uid 136)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum VariantsForAirCategory200Bird {
    #[default]
    BirdWithFish = 1,
    VPatternFlockShape = 2,
    CircularFlockShape = 3,
    IrregularFlockShape = 4,
}

impl VariantsForAirCategory200Bird {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::BirdWithFish),
            2 => Some(Self::VPatternFlockShape),
            3 => Some(Self::CircularFlockShape),
            4 => Some(Self::IrregularFlockShape),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::BirdWithFish => "Bird with Fish",
            Self::VPatternFlockShape => "V-Pattern Flock Shape",
            Self::CircularFlockShape => "Circular Flock Shape",
            Self::IrregularFlockShape => "Irregular Flock Shape",
        }
    }
}


impl Marshal for VariantsForAirCategory200Bird {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for VariantsForAirCategory200Bird {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::BirdWithFish))
    }
}

impl PduSize for VariantsForAirCategory200Bird {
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
        let original = VariantsForAirCategory200Bird::BirdWithFish;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = VariantsForAirCategory200Bird::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = VariantsForAirCategory200Bird::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, VariantsForAirCategory200Bird::BirdWithFish);
    }
}
