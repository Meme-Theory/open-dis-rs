use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Mode 5 Level Selection [UID 412] (SISO-REF-010 uid 412)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Mode5LevelSelection {
    #[default]
    Mode5Level1 = 0,
    Mode5Level2 = 1,
}

impl Mode5LevelSelection {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Mode5Level1),
            1 => Some(Self::Mode5Level2),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Mode5Level1 => "Mode 5 Level 1",
            Self::Mode5Level2 => "Mode 5 Level 2",
        }
    }
}


impl Marshal for Mode5LevelSelection {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Mode5LevelSelection {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Mode5Level1))
    }
}

impl PduSize for Mode5LevelSelection {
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
        let original = Mode5LevelSelection::Mode5Level1;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Mode5LevelSelection::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Mode5LevelSelection::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Mode5LevelSelection::Mode5Level1);
    }
}
