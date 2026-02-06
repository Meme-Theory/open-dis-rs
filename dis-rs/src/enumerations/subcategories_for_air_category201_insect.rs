use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Subcategories for Air Category 201 - Insect [UID 111] (SISO-REF-010 uid 111)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SubcategoriesForAirCategory201Insect {
    #[default]
    Moth = 1,
    Butterfly = 2,
    Fly = 20,
    Mosquito = 30,
    Wasp = 40,
    Bee = 50,
    Beetle = 60,
    Dragonfly = 70,
    Locust = 80,
}

impl SubcategoriesForAirCategory201Insect {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Moth),
            2 => Some(Self::Butterfly),
            20 => Some(Self::Fly),
            30 => Some(Self::Mosquito),
            40 => Some(Self::Wasp),
            50 => Some(Self::Bee),
            60 => Some(Self::Beetle),
            70 => Some(Self::Dragonfly),
            80 => Some(Self::Locust),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Moth => "Moth",
            Self::Butterfly => "Butterfly",
            Self::Fly => "Fly",
            Self::Mosquito => "Mosquito",
            Self::Wasp => "Wasp",
            Self::Bee => "Bee",
            Self::Beetle => "Beetle",
            Self::Dragonfly => "Dragonfly",
            Self::Locust => "Locust",
        }
    }
}


impl Marshal for SubcategoriesForAirCategory201Insect {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SubcategoriesForAirCategory201Insect {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Moth))
    }
}

impl PduSize for SubcategoriesForAirCategory201Insect {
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
        let original = SubcategoriesForAirCategory201Insect::Moth;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = SubcategoriesForAirCategory201Insect::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SubcategoriesForAirCategory201Insect::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SubcategoriesForAirCategory201Insect::Moth);
    }
}
