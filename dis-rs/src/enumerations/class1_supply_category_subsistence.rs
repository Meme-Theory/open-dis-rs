use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Class 1 Supply Category - Subsistence [UID 601] (SISO-REF-010 uid 601)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Class1SupplyCategorySubsistence {
    #[default]
    Other = 1,
    ANonPerishable = 2,
    CCombatRations = 3,
    RRefrigerated = 4,
    SOtherNonRefrigerated = 5,
    WWater = 6,
}

impl Class1SupplyCategorySubsistence {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Other),
            2 => Some(Self::ANonPerishable),
            3 => Some(Self::CCombatRations),
            4 => Some(Self::RRefrigerated),
            5 => Some(Self::SOtherNonRefrigerated),
            6 => Some(Self::WWater),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::ANonPerishable => "A - Non-Perishable",
            Self::CCombatRations => "C - Combat Rations",
            Self::RRefrigerated => "R - Refrigerated",
            Self::SOtherNonRefrigerated => "S - Other Non-Refrigerated",
            Self::WWater => "W - Water",
        }
    }
}


impl Marshal for Class1SupplyCategorySubsistence {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Class1SupplyCategorySubsistence {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for Class1SupplyCategorySubsistence {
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
        let original = Class1SupplyCategorySubsistence::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = Class1SupplyCategorySubsistence::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Class1SupplyCategorySubsistence::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Class1SupplyCategorySubsistence::Other);
    }
}
