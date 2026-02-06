use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IFF-Alternate Mode 4 Challenge/Reply [UID 96] (SISO-REF-010 uid 96)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IffAlternateMode4ChallengeReply {
    #[default]
    NoStatement = 0,
    Valid = 1,
    Invalid = 2,
    NoResponse = 3,
    UnableToVerify = 4,
}

impl IffAlternateMode4ChallengeReply {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Valid),
            2 => Some(Self::Invalid),
            3 => Some(Self::NoResponse),
            4 => Some(Self::UnableToVerify),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::Valid => "Valid",
            Self::Invalid => "Invalid",
            Self::NoResponse => "No response",
            Self::UnableToVerify => "Unable to Verify",
        }
    }
}


impl Marshal for IffAlternateMode4ChallengeReply {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IffAlternateMode4ChallengeReply {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for IffAlternateMode4ChallengeReply {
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
        let original = IffAlternateMode4ChallengeReply::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IffAlternateMode4ChallengeReply::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IffAlternateMode4ChallengeReply::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IffAlternateMode4ChallengeReply::NoStatement);
    }
}
