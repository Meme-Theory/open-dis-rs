use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Command and Control (C2) Role [UID 762] (SISO-REF-010 uid 762)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CommandAndControlUid762 {
    #[default]
    NoStatement = 0,
    Commander = 1,
    Subordinate = 2,
    CommanderAndSubordinate = 3,
    Reserved = 4,
    Peer = 5,
}

impl CommandAndControlUid762 {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Commander),
            2 => Some(Self::Subordinate),
            3 => Some(Self::CommanderAndSubordinate),
            4 => Some(Self::Reserved),
            5 => Some(Self::Peer),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No statement",
            Self::Commander => "Commander",
            Self::Subordinate => "Subordinate",
            Self::CommanderAndSubordinate => "Commander and Subordinate",
            Self::Reserved => "(Reserved)",
            Self::Peer => "Peer",
        }
    }
}


impl Marshal for CommandAndControlUid762 {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CommandAndControlUid762 {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for CommandAndControlUid762 {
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
        let original = CommandAndControlUid762::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = CommandAndControlUid762::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CommandAndControlUid762::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CommandAndControlUid762::NoStatement);
    }
}
