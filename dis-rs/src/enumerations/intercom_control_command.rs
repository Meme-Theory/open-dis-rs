use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Intercom Control-Command [UID 182] (SISO-REF-010 uid 182)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IntercomControlCommand {
    #[default]
    NoCommand = 0,
    Status = 1,
    Connect = 2,
    Disconnect = 3,
    Reset = 4,
    On = 5,
    Off = 6,
}

impl IntercomControlCommand {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoCommand),
            1 => Some(Self::Status),
            2 => Some(Self::Connect),
            3 => Some(Self::Disconnect),
            4 => Some(Self::Reset),
            5 => Some(Self::On),
            6 => Some(Self::Off),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoCommand => "No Command",
            Self::Status => "Status",
            Self::Connect => "Connect",
            Self::Disconnect => "Disconnect",
            Self::Reset => "Reset",
            Self::On => "On",
            Self::Off => "Off",
        }
    }
}


impl Marshal for IntercomControlCommand {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IntercomControlCommand {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoCommand))
    }
}

impl PduSize for IntercomControlCommand {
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
        let original = IntercomControlCommand::NoCommand;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IntercomControlCommand::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IntercomControlCommand::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IntercomControlCommand::NoCommand);
    }
}
