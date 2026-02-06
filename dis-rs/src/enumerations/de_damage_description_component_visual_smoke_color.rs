use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// DE Damage Description-Component Visual Smoke Color [UID 316] (SISO-REF-010 uid 316)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DeDamageDescriptionComponentVisualSmokeColor {
    #[default]
    NoSmoke = 0,
    White = 1,
    Gray = 2,
    Black = 3,
}

impl DeDamageDescriptionComponentVisualSmokeColor {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoSmoke),
            1 => Some(Self::White),
            2 => Some(Self::Gray),
            3 => Some(Self::Black),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoSmoke => "No Smoke",
            Self::White => "White",
            Self::Gray => "Gray",
            Self::Black => "Black",
        }
    }
}


impl Marshal for DeDamageDescriptionComponentVisualSmokeColor {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for DeDamageDescriptionComponentVisualSmokeColor {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoSmoke))
    }
}

impl PduSize for DeDamageDescriptionComponentVisualSmokeColor {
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
        let original = DeDamageDescriptionComponentVisualSmokeColor::NoSmoke;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = DeDamageDescriptionComponentVisualSmokeColor::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = DeDamageDescriptionComponentVisualSmokeColor::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, DeDamageDescriptionComponentVisualSmokeColor::NoSmoke);
    }
}
