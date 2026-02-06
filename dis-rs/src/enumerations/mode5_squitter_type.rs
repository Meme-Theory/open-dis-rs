use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Mode 5 Squitter Type [UID 352] (SISO-REF-010 uid 352)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Mode5SquitterType {
    #[default]
    NotCapable = 0,
    Short = 1,
    Extended = 2,
}

impl Mode5SquitterType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotCapable),
            1 => Some(Self::Short),
            2 => Some(Self::Extended),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotCapable => "Not Capable",
            Self::Short => "Short",
            Self::Extended => "Extended",
        }
    }
}


impl Marshal for Mode5SquitterType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Mode5SquitterType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotCapable))
    }
}

impl PduSize for Mode5SquitterType {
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
        let original = Mode5SquitterType::NotCapable;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Mode5SquitterType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Mode5SquitterType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Mode5SquitterType::NotCapable);
    }
}
