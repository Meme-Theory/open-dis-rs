use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Add Variants for Subsurface Categories Fish, Mollusk, Crustacean, and Insect [UID 138] (SISO-REF-010 uid 138)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AddVariantsForSubsurfaceCategoriesFishMolluskCrustaceanAndInsect {
    #[default]
    Black = 1,
    Green = 2,
    Spotted = 3,
    Red = 4,
    Brown = 5,
    Blue = 6,
    Silver = 7,
    Grey = 8,
}

impl AddVariantsForSubsurfaceCategoriesFishMolluskCrustaceanAndInsect {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Black),
            2 => Some(Self::Green),
            3 => Some(Self::Spotted),
            4 => Some(Self::Red),
            5 => Some(Self::Brown),
            6 => Some(Self::Blue),
            7 => Some(Self::Silver),
            8 => Some(Self::Grey),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Black => "Black",
            Self::Green => "Green",
            Self::Spotted => "Spotted",
            Self::Red => "Red",
            Self::Brown => "Brown",
            Self::Blue => "Blue",
            Self::Silver => "Silver",
            Self::Grey => "Grey",
        }
    }
}


impl Marshal for AddVariantsForSubsurfaceCategoriesFishMolluskCrustaceanAndInsect {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AddVariantsForSubsurfaceCategoriesFishMolluskCrustaceanAndInsect {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Black))
    }
}

impl PduSize for AddVariantsForSubsurfaceCategoriesFishMolluskCrustaceanAndInsect {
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
        let original = AddVariantsForSubsurfaceCategoriesFishMolluskCrustaceanAndInsect::Black;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = AddVariantsForSubsurfaceCategoriesFishMolluskCrustaceanAndInsect::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AddVariantsForSubsurfaceCategoriesFishMolluskCrustaceanAndInsect::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AddVariantsForSubsurfaceCategoriesFishMolluskCrustaceanAndInsect::Black);
    }
}
