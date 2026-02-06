use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Command and Control (C2) Component [UID 761] (SISO-REF-010 uid 761)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CommandAndControlUid761 {
    #[default]
    NoStatement = 0,
    Decider = 1,
    Tracker = 2,
    Shooter = 3,
    Jammer = 4,
}

impl CommandAndControlUid761 {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Decider),
            2 => Some(Self::Tracker),
            3 => Some(Self::Shooter),
            4 => Some(Self::Jammer),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No statement",
            Self::Decider => "Decider",
            Self::Tracker => "Tracker",
            Self::Shooter => "Shooter",
            Self::Jammer => "Jammer",
        }
    }
}


impl Marshal for CommandAndControlUid761 {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CommandAndControlUid761 {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for CommandAndControlUid761 {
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
        let original = CommandAndControlUid761::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = CommandAndControlUid761::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CommandAndControlUid761::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CommandAndControlUid761::NoStatement);
    }
}
