use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Reply Amplification [UID 373] (SISO-REF-010 uid 373)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ReplyAmplification {
    #[default]
    NoStatement = 0,
    Complete = 1,
    Limted = 2,
    UnableToRespond = 3,
}

impl ReplyAmplification {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Complete),
            2 => Some(Self::Limted),
            3 => Some(Self::UnableToRespond),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::Complete => "Complete",
            Self::Limted => "Limted",
            Self::UnableToRespond => "Unable to Respond",
        }
    }
}


impl Marshal for ReplyAmplification {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ReplyAmplification {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for ReplyAmplification {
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
        let original = ReplyAmplification::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ReplyAmplification::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ReplyAmplification::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ReplyAmplification::NoStatement);
    }
}
