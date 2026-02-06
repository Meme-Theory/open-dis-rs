use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Mode 5 Location Errors [UID 423] (SISO-REF-010 uid 423)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Mode5LocationErrors {
    #[default]
    NoLocationErrors = 0,
    IffDataRecordPresent = 1,
}

impl Mode5LocationErrors {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoLocationErrors),
            1 => Some(Self::IffDataRecordPresent),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoLocationErrors => "No Location Errors",
            Self::IffDataRecordPresent => "IFF Data Record Present",
        }
    }
}


impl Marshal for Mode5LocationErrors {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Mode5LocationErrors {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoLocationErrors))
    }
}

impl PduSize for Mode5LocationErrors {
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
        let original = Mode5LocationErrors::NoLocationErrors;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Mode5LocationErrors::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Mode5LocationErrors::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Mode5LocationErrors::NoLocationErrors);
    }
}
