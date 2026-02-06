use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Link 16 Version [UID 800] (SISO-REF-010 uid 800)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Link16Version {
    #[default]
    NoStatement = 0,
    MilStd6016c = 1,
    MilStd6016d = 2,
    MilStd6016e = 3,
    MilStd6016f = 4,
    MilStd6016fC1 = 5,
    MilStd6016g = 6,
    MilStd6016h = 7,
    Stanag5516Ed3 = 103,
    Stanag5516Ed4 = 104,
    Stanag5516Ed5 = 105,
    Stanag5516Ed6 = 106,
    Stanag5516Ed8 = 108,
}

impl Link16Version {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::MilStd6016c),
            2 => Some(Self::MilStd6016d),
            3 => Some(Self::MilStd6016e),
            4 => Some(Self::MilStd6016f),
            5 => Some(Self::MilStd6016fC1),
            6 => Some(Self::MilStd6016g),
            7 => Some(Self::MilStd6016h),
            103 => Some(Self::Stanag5516Ed3),
            104 => Some(Self::Stanag5516Ed4),
            105 => Some(Self::Stanag5516Ed5),
            106 => Some(Self::Stanag5516Ed6),
            108 => Some(Self::Stanag5516Ed8),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::MilStd6016c => "MIL-STD-6016C",
            Self::MilStd6016d => "MIL-STD-6016D",
            Self::MilStd6016e => "MIL-STD-6016E",
            Self::MilStd6016f => "MIL-STD-6016F",
            Self::MilStd6016fC1 => "MIL-STD-6016F C1",
            Self::MilStd6016g => "MIL-STD-6016G",
            Self::MilStd6016h => "MIL-STD-6016H",
            Self::Stanag5516Ed3 => "STANAG 5516 Ed 3",
            Self::Stanag5516Ed4 => "STANAG 5516 Ed 4",
            Self::Stanag5516Ed5 => "STANAG 5516 Ed 5",
            Self::Stanag5516Ed6 => "STANAG 5516 Ed 6",
            Self::Stanag5516Ed8 => "STANAG 5516 Ed 8",
        }
    }
}


impl Marshal for Link16Version {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Link16Version {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for Link16Version {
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
        let original = Link16Version::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Link16Version::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Link16Version::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Link16Version::NoStatement);
    }
}
