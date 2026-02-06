use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Add Variants for Air Category 201 - Insect [UID 137] (SISO-REF-010 uid 137)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AddVariantsForAirCategory201Insect {
    #[default]
    VerticalShapedInsectSwarm = 1,
    CircularShapedInsectSwarm = 2,
    IrregularShapedInsectSwarm = 3,
}

impl AddVariantsForAirCategory201Insect {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::VerticalShapedInsectSwarm),
            2 => Some(Self::CircularShapedInsectSwarm),
            3 => Some(Self::IrregularShapedInsectSwarm),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::VerticalShapedInsectSwarm => "Vertical Shaped Insect Swarm",
            Self::CircularShapedInsectSwarm => "Circular Shaped Insect Swarm",
            Self::IrregularShapedInsectSwarm => "Irregular Shaped Insect Swarm",
        }
    }
}


impl Marshal for AddVariantsForAirCategory201Insect {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AddVariantsForAirCategory201Insect {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::VerticalShapedInsectSwarm))
    }
}

impl PduSize for AddVariantsForAirCategory201Insect {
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
        let original = AddVariantsForAirCategory201Insect::VerticalShapedInsectSwarm;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = AddVariantsForAirCategory201Insect::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AddVariantsForAirCategory201Insect::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AddVariantsForAirCategory201Insect::VerticalShapedInsectSwarm);
    }
}
