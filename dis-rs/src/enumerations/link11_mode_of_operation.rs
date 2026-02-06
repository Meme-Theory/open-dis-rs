use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Link 11 Mode of Operation [UID 470] (SISO-REF-010 uid 470)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Link11ModeOfOperation {
    #[default]
    NoStatement = 0,
    NetSync = 1,
    NetTest = 2,
    RollCall = 3,
    ShortBroadcast = 4,
    Broadcast = 5,
}

impl Link11ModeOfOperation {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::NetSync),
            2 => Some(Self::NetTest),
            3 => Some(Self::RollCall),
            4 => Some(Self::ShortBroadcast),
            5 => Some(Self::Broadcast),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::NetSync => "Net Sync",
            Self::NetTest => "Net Test",
            Self::RollCall => "Roll Call",
            Self::ShortBroadcast => "Short Broadcast",
            Self::Broadcast => "Broadcast",
        }
    }
}


impl Marshal for Link11ModeOfOperation {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Link11ModeOfOperation {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for Link11ModeOfOperation {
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
        let original = Link11ModeOfOperation::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Link11ModeOfOperation::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Link11ModeOfOperation::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Link11ModeOfOperation::NoStatement);
    }
}
