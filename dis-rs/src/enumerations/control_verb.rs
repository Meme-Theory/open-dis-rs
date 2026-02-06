use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Control Verb [UID 768] (SISO-REF-010 uid 768)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ControlVerb {
    #[default]
    NoStatement = 0,
    Alert = 1,
    Ready = 2,
    Accept = 3,
    Reject = 4,
    Splash = 5,
    NotReady = 6,
    Command = 10,
    Report = 11,
    Release = 12,
    Find = 13,
    Fix = 14,
    Identify = 15,
    Engage = 16,
    Drop = 17,
    Radiate = 18,
    Decoy = 19,
    Status = 30,
    Promote = 31,
    Demote = 32,
    Describe = 33,
    Attach = 34,
}

impl ControlVerb {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Alert),
            2 => Some(Self::Ready),
            3 => Some(Self::Accept),
            4 => Some(Self::Reject),
            5 => Some(Self::Splash),
            6 => Some(Self::NotReady),
            10 => Some(Self::Command),
            11 => Some(Self::Report),
            12 => Some(Self::Release),
            13 => Some(Self::Find),
            14 => Some(Self::Fix),
            15 => Some(Self::Identify),
            16 => Some(Self::Engage),
            17 => Some(Self::Drop),
            18 => Some(Self::Radiate),
            19 => Some(Self::Decoy),
            30 => Some(Self::Status),
            31 => Some(Self::Promote),
            32 => Some(Self::Demote),
            33 => Some(Self::Describe),
            34 => Some(Self::Attach),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::Alert => "Alert",
            Self::Ready => "Ready",
            Self::Accept => "Accept",
            Self::Reject => "Reject",
            Self::Splash => "Splash",
            Self::NotReady => "Not Ready",
            Self::Command => "Command",
            Self::Report => "Report",
            Self::Release => "Release",
            Self::Find => "Find",
            Self::Fix => "Fix",
            Self::Identify => "Identify",
            Self::Engage => "Engage",
            Self::Drop => "Drop",
            Self::Radiate => "Radiate",
            Self::Decoy => "Decoy",
            Self::Status => "Status",
            Self::Promote => "Promote",
            Self::Demote => "Demote",
            Self::Describe => "Describe",
            Self::Attach => "Attach",
        }
    }
}


impl Marshal for ControlVerb {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ControlVerb {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for ControlVerb {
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
        let original = ControlVerb::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ControlVerb::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ControlVerb::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ControlVerb::NoStatement);
    }
}
