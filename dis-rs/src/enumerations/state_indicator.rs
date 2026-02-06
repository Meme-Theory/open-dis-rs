use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// State Indicator [UID 300] (SISO-REF-010 uid 300)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum StateIndicator {
    #[default]
    HeartbeatUpdate = 0,
    ChangedData = 1,
    HasCeased = 2,
}

impl StateIndicator {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::HeartbeatUpdate),
            1 => Some(Self::ChangedData),
            2 => Some(Self::HasCeased),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::HeartbeatUpdate => "Heartbeat Update",
            Self::ChangedData => "Changed Data",
            Self::HasCeased => "Has Ceased",
        }
    }
}


impl Marshal for StateIndicator {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for StateIndicator {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::HeartbeatUpdate))
    }
}

impl PduSize for StateIndicator {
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
        let original = StateIndicator::HeartbeatUpdate;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = StateIndicator::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = StateIndicator::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, StateIndicator::HeartbeatUpdate);
    }
}
