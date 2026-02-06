use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// UA-Acoustic System Name [UID 144] (SISO-REF-010 uid 144)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum UaAcousticSystemName {
    #[default]
    Other = 0,
    AnBqq5 = 1,
    AnSsq62 = 2,
    AnSqs23 = 3,
    AnSqs26 = 4,
    AnSqs53 = 5,
    Alfs = 6,
    Lfa = 7,
    AnAqs901 = 8,
    AnAqs902 = 9,
}

impl UaAcousticSystemName {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::AnBqq5),
            2 => Some(Self::AnSsq62),
            3 => Some(Self::AnSqs23),
            4 => Some(Self::AnSqs26),
            5 => Some(Self::AnSqs53),
            6 => Some(Self::Alfs),
            7 => Some(Self::Lfa),
            8 => Some(Self::AnAqs901),
            9 => Some(Self::AnAqs902),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::AnBqq5 => "AN/BQQ-5",
            Self::AnSsq62 => "AN/SSQ-62",
            Self::AnSqs23 => "AN/SQS-23",
            Self::AnSqs26 => "AN/SQS-26",
            Self::AnSqs53 => "AN/SQS-53",
            Self::Alfs => "ALFS",
            Self::Lfa => "LFA",
            Self::AnAqs901 => "AN/AQS-901",
            Self::AnAqs902 => "AN/AQS-902",
        }
    }
}


impl Marshal for UaAcousticSystemName {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for UaAcousticSystemName {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for UaAcousticSystemName {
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
        let original = UaAcousticSystemName::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = UaAcousticSystemName::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = UaAcousticSystemName::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, UaAcousticSystemName::Other);
    }
}
