use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Subcategories for Subsurface Category 202 - Mollusk [UID 122] (SISO-REF-010 uid 122)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SubcategoriesForSubsurfaceCategory202 {
    #[default]
    Snail = 1,
    Slug = 10,
    Octopus = 20,
    Squid = 30,
    Cuttlefish = 40,
    Clam = 50,
    Muscle = 60,
    Oyster = 70,
    Scallop = 80,
}

impl SubcategoriesForSubsurfaceCategory202 {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Snail),
            10 => Some(Self::Slug),
            20 => Some(Self::Octopus),
            30 => Some(Self::Squid),
            40 => Some(Self::Cuttlefish),
            50 => Some(Self::Clam),
            60 => Some(Self::Muscle),
            70 => Some(Self::Oyster),
            80 => Some(Self::Scallop),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Snail => "Snail",
            Self::Slug => "Slug",
            Self::Octopus => "Octopus",
            Self::Squid => "Squid",
            Self::Cuttlefish => "Cuttlefish",
            Self::Clam => "Clam",
            Self::Muscle => "Muscle",
            Self::Oyster => "Oyster",
            Self::Scallop => "Scallop",
        }
    }
}


impl Marshal for SubcategoriesForSubsurfaceCategory202 {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SubcategoriesForSubsurfaceCategory202 {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Snail))
    }
}

impl PduSize for SubcategoriesForSubsurfaceCategory202 {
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
        let original = SubcategoriesForSubsurfaceCategory202::Snail;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = SubcategoriesForSubsurfaceCategory202::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SubcategoriesForSubsurfaceCategory202::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SubcategoriesForSubsurfaceCategory202::Snail);
    }
}
