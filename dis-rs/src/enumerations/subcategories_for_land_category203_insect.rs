use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Subcategories for Land Category 203 - Insect [UID 103] (SISO-REF-010 uid 103)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SubcategoriesForLandCategory203Insect {
    #[default]
    Beetle = 1,
    Mantis = 60,
    Cockroach = 70,
    ArmyAnt = 80,
    FireAnt = 81,
    Grasshopper = 90,
    Centipede = 100,
}

impl SubcategoriesForLandCategory203Insect {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Beetle),
            60 => Some(Self::Mantis),
            70 => Some(Self::Cockroach),
            80 => Some(Self::ArmyAnt),
            81 => Some(Self::FireAnt),
            90 => Some(Self::Grasshopper),
            100 => Some(Self::Centipede),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Beetle => "Beetle",
            Self::Mantis => "Mantis",
            Self::Cockroach => "Cockroach",
            Self::ArmyAnt => "Army Ant",
            Self::FireAnt => "Fire Ant",
            Self::Grasshopper => "Grasshopper",
            Self::Centipede => "Centipede",
        }
    }
}


impl Marshal for SubcategoriesForLandCategory203Insect {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SubcategoriesForLandCategory203Insect {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Beetle))
    }
}

impl PduSize for SubcategoriesForLandCategory203Insect {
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
        let original = SubcategoriesForLandCategory203Insect::Beetle;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = SubcategoriesForLandCategory203Insect::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SubcategoriesForLandCategory203Insect::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SubcategoriesForLandCategory203Insect::Beetle);
    }
}
