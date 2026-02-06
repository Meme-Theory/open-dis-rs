use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Animal Life Form Group Size Range Enumeration for all Domains [UID 130] (SISO-REF-010 uid 130)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AnimalLifeFormGroupSizeRangeEnumerationForAllDomains {
    #[default]
    NumberOfAnimalsRangeFrom201To249 = 201,
    NumberOfAnimalsRangeFrom250To299 = 202,
    NumberOfAnimalsRangeFrom300To399 = 203,
    NumberOfAnimalsRangeFrom400To499 = 204,
    NumberOfAnimalsRangeFrom500To999 = 205,
    NumberOfAnimalsRangeFrom1000To1499 = 206,
    NumberOfAnimalsRangeFrom1500To1999 = 207,
    NumberOfAnimalsRangeFrom2000To2999 = 208,
    NumberOfAnimalsRangeFrom3000To4999 = 210,
    NumberOfAnimalsRangeFrom5000To6999 = 212,
    NumberOfAnimalsRangeFrom7000To9999 = 214,
    NumberOfAnimalsRangeFrom10000To19999 = 216,
    NumberOfAnimalsRangeFrom20000To50000 = 218,
    NumberOfAnimalsRangeGreaterThan50000 = 220,
}

impl AnimalLifeFormGroupSizeRangeEnumerationForAllDomains {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            201 => Some(Self::NumberOfAnimalsRangeFrom201To249),
            202 => Some(Self::NumberOfAnimalsRangeFrom250To299),
            203 => Some(Self::NumberOfAnimalsRangeFrom300To399),
            204 => Some(Self::NumberOfAnimalsRangeFrom400To499),
            205 => Some(Self::NumberOfAnimalsRangeFrom500To999),
            206 => Some(Self::NumberOfAnimalsRangeFrom1000To1499),
            207 => Some(Self::NumberOfAnimalsRangeFrom1500To1999),
            208 => Some(Self::NumberOfAnimalsRangeFrom2000To2999),
            210 => Some(Self::NumberOfAnimalsRangeFrom3000To4999),
            212 => Some(Self::NumberOfAnimalsRangeFrom5000To6999),
            214 => Some(Self::NumberOfAnimalsRangeFrom7000To9999),
            216 => Some(Self::NumberOfAnimalsRangeFrom10000To19999),
            218 => Some(Self::NumberOfAnimalsRangeFrom20000To50000),
            220 => Some(Self::NumberOfAnimalsRangeGreaterThan50000),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NumberOfAnimalsRangeFrom201To249 => "Number of animals range from 201 to 249",
            Self::NumberOfAnimalsRangeFrom250To299 => "Number of animals range from 250 to 299",
            Self::NumberOfAnimalsRangeFrom300To399 => "Number of animals range from 300 to 399",
            Self::NumberOfAnimalsRangeFrom400To499 => "Number of animals range from 400 to 499",
            Self::NumberOfAnimalsRangeFrom500To999 => "Number of animals range from 500 to 999",
            Self::NumberOfAnimalsRangeFrom1000To1499 => "Number of animals range from 1,000 to 1,499",
            Self::NumberOfAnimalsRangeFrom1500To1999 => "Number of animals range from 1,500 to 1,999",
            Self::NumberOfAnimalsRangeFrom2000To2999 => "Number of animals range from 2,000 to 2,999",
            Self::NumberOfAnimalsRangeFrom3000To4999 => "Number of animals range from 3,000 to 4,999",
            Self::NumberOfAnimalsRangeFrom5000To6999 => "Number of animals range from 5,000 to 6,999",
            Self::NumberOfAnimalsRangeFrom7000To9999 => "Number of animals range from 7,000 to 9,999",
            Self::NumberOfAnimalsRangeFrom10000To19999 => "Number of animals range from 10,000 to 19,999",
            Self::NumberOfAnimalsRangeFrom20000To50000 => "Number of animals range from 20,000 to 50,000",
            Self::NumberOfAnimalsRangeGreaterThan50000 => "Number of animals range greater than 50,000",
        }
    }
}


impl Marshal for AnimalLifeFormGroupSizeRangeEnumerationForAllDomains {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AnimalLifeFormGroupSizeRangeEnumerationForAllDomains {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NumberOfAnimalsRangeFrom201To249))
    }
}

impl PduSize for AnimalLifeFormGroupSizeRangeEnumerationForAllDomains {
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
        let original = AnimalLifeFormGroupSizeRangeEnumerationForAllDomains::NumberOfAnimalsRangeFrom201To249;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [201]);
        let decoded = AnimalLifeFormGroupSizeRangeEnumerationForAllDomains::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AnimalLifeFormGroupSizeRangeEnumerationForAllDomains::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AnimalLifeFormGroupSizeRangeEnumerationForAllDomains::NumberOfAnimalsRangeFrom201To249);
    }
}
