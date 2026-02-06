use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Mode 5 Reply [UID 350] (SISO-REF-010 uid 350)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Mode5Reply {
    #[default]
    NoResponse = 0,
    Valid = 1,
    Invalid = 2,
    UnableToVerify = 3,
}

impl Mode5Reply {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoResponse),
            1 => Some(Self::Valid),
            2 => Some(Self::Invalid),
            3 => Some(Self::UnableToVerify),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoResponse => "No Response",
            Self::Valid => "Valid",
            Self::Invalid => "Invalid",
            Self::UnableToVerify => "Unable to Verify",
        }
    }
}


impl Marshal for Mode5Reply {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Mode5Reply {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoResponse))
    }
}

impl PduSize for Mode5Reply {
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
        let original = Mode5Reply::NoResponse;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Mode5Reply::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Mode5Reply::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Mode5Reply::NoResponse);
    }
}
