use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form Extra-Personal Data [UID 477] (SISO-REF-010 uid 477)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormExtraPersonalData {
    #[default]
    NotSpecified = 0,
    Asian = 1,
    PacificIslander = 2,
    Black = 3,
    EastAsian = 4,
    Hispanic = 5,
    White = 6,
    Arab = 7,
    HomogenousCountryCode = 8,
    IndigenousCountryCode = 9,
    Infant0Months1Year = 10,
    Toddler13Years = 20,
    Child310Years = 30,
    Adolescent1012Years = 40,
    Teenager1316Years = 50,
    YoungAdult1725Years = 60,
    Adult2555Years = 70,
    SeniorAdult5570Years = 80,
    Elderly71PlusYears = 90,
    Female = 100,
    Asian2 = 101,
    PacificIslander2 = 102,
    Black2 = 103,
    EastAsian2 = 104,
    Hispanic2 = 105,
    White2 = 106,
    Arab2 = 107,
    HomogenousCountryCode2 = 108,
    IndigenousCountryCode2 = 109,
    Infant0Months1Year2 = 110,
    Toddler13Years2 = 120,
    Child310Years2 = 130,
    Adolescent1012Years2 = 140,
    Teenager1316Years2 = 150,
    YoungAdult1725Years2 = 160,
    Adult2555Years2 = 170,
    SeniorAdult5570Years2 = 180,
    Elderly71PlusYears2 = 190,
}

impl LifeFormExtraPersonalData {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotSpecified),
            1 => Some(Self::Asian),
            2 => Some(Self::PacificIslander),
            3 => Some(Self::Black),
            4 => Some(Self::EastAsian),
            5 => Some(Self::Hispanic),
            6 => Some(Self::White),
            7 => Some(Self::Arab),
            8 => Some(Self::HomogenousCountryCode),
            9 => Some(Self::IndigenousCountryCode),
            10 => Some(Self::Infant0Months1Year),
            20 => Some(Self::Toddler13Years),
            30 => Some(Self::Child310Years),
            40 => Some(Self::Adolescent1012Years),
            50 => Some(Self::Teenager1316Years),
            60 => Some(Self::YoungAdult1725Years),
            70 => Some(Self::Adult2555Years),
            80 => Some(Self::SeniorAdult5570Years),
            90 => Some(Self::Elderly71PlusYears),
            100 => Some(Self::Female),
            101 => Some(Self::Asian2),
            102 => Some(Self::PacificIslander2),
            103 => Some(Self::Black2),
            104 => Some(Self::EastAsian2),
            105 => Some(Self::Hispanic2),
            106 => Some(Self::White2),
            107 => Some(Self::Arab2),
            108 => Some(Self::HomogenousCountryCode2),
            109 => Some(Self::IndigenousCountryCode2),
            110 => Some(Self::Infant0Months1Year2),
            120 => Some(Self::Toddler13Years2),
            130 => Some(Self::Child310Years2),
            140 => Some(Self::Adolescent1012Years2),
            150 => Some(Self::Teenager1316Years2),
            160 => Some(Self::YoungAdult1725Years2),
            170 => Some(Self::Adult2555Years2),
            180 => Some(Self::SeniorAdult5570Years2),
            190 => Some(Self::Elderly71PlusYears2),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotSpecified => "Not Specified (Male)",
            Self::Asian => "Asian (Male)",
            Self::PacificIslander => "Pacific Islander (Male)",
            Self::Black => "Black (Male)",
            Self::EastAsian => "East Asian (Male)",
            Self::Hispanic => "Hispanic (Male)",
            Self::White => "White (Male)",
            Self::Arab => "Arab (Male)",
            Self::HomogenousCountryCode => "Homogenous Country Code (Male)",
            Self::IndigenousCountryCode => "Indigenous Country Code (Male)",
            Self::Infant0Months1Year => "Infant (0 months-1 year) (Male)",
            Self::Toddler13Years => "Toddler (1-3 years) (Male)",
            Self::Child310Years => "Child (3-10 years) (Male)",
            Self::Adolescent1012Years => "Adolescent (10-12 years) (Male)",
            Self::Teenager1316Years => "Teenager (13-16 years) (Male)",
            Self::YoungAdult1725Years => "Young Adult (17-25 years) (Male)",
            Self::Adult2555Years => "Adult (25-55 years) (Male)",
            Self::SeniorAdult5570Years => "Senior Adult (55-70 years) (Male)",
            Self::Elderly71PlusYears => "Elderly (71+ years) (Male)",
            Self::Female => "Female",
            Self::Asian2 => "Asian (Female)",
            Self::PacificIslander2 => "Pacific Islander (Female)",
            Self::Black2 => "Black (Female)",
            Self::EastAsian2 => "East Asian (Female)",
            Self::Hispanic2 => "Hispanic (Female)",
            Self::White2 => "White (Female)",
            Self::Arab2 => "Arab (Female)",
            Self::HomogenousCountryCode2 => "Homogenous Country Code (Female)",
            Self::IndigenousCountryCode2 => "Indigenous Country Code (Female)",
            Self::Infant0Months1Year2 => "Infant (0 months-1 year) (Female)",
            Self::Toddler13Years2 => "Toddler (1-3 years) (Female)",
            Self::Child310Years2 => "Child (3-10 years) (Female)",
            Self::Adolescent1012Years2 => "Adolescent (10-12 years) (Female)",
            Self::Teenager1316Years2 => "Teenager (13-16 years) (Female)",
            Self::YoungAdult1725Years2 => "Young Adult (17-25 years) (Female)",
            Self::Adult2555Years2 => "Adult (25-55 years) (Female)",
            Self::SeniorAdult5570Years2 => "Senior Adult (55-70 years) (Female)",
            Self::Elderly71PlusYears2 => "Elderly (71+ years) (Female)",
        }
    }
}


impl Marshal for LifeFormExtraPersonalData {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormExtraPersonalData {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotSpecified))
    }
}

impl PduSize for LifeFormExtraPersonalData {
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
        let original = LifeFormExtraPersonalData::NotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormExtraPersonalData::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormExtraPersonalData::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormExtraPersonalData::NotSpecified);
    }
}
