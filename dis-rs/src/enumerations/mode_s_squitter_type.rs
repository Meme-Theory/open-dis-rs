use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Mode S Squitter Type [UID 354] (SISO-REF-010 uid 354)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ModeSSquitterType {
    #[default]
    NotCapable = 0,
    Acquisition = 1,
    Extended = 2,
    Short = 3,
}

impl ModeSSquitterType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotCapable),
            1 => Some(Self::Acquisition),
            2 => Some(Self::Extended),
            3 => Some(Self::Short),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotCapable => "Not Capable",
            Self::Acquisition => "Acquisition",
            Self::Extended => "Extended",
            Self::Short => "Short",
        }
    }
}


impl Marshal for ModeSSquitterType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ModeSSquitterType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotCapable))
    }
}

impl PduSize for ModeSSquitterType {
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
        let original = ModeSSquitterType::NotCapable;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ModeSSquitterType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ModeSSquitterType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ModeSSquitterType::NotCapable);
    }
}
