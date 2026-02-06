use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Link 11 Data Terminal Set Indicator [UID 469] (SISO-REF-010 uid 469)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Link11DataTerminalSetIndicator {
    #[default]
    NoStatement = 0,
    Transmit = 1,
    Receive = 2,
    NetBusy = 3,
    TransmitDataError = 4,
    ReceiveDataError = 5,
    CodeError = 6,
    SynchronizationComplete = 7,
}

impl Link11DataTerminalSetIndicator {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Transmit),
            2 => Some(Self::Receive),
            3 => Some(Self::NetBusy),
            4 => Some(Self::TransmitDataError),
            5 => Some(Self::ReceiveDataError),
            6 => Some(Self::CodeError),
            7 => Some(Self::SynchronizationComplete),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::Transmit => "Transmit",
            Self::Receive => "Receive",
            Self::NetBusy => "Net Busy",
            Self::TransmitDataError => "Transmit Data Error",
            Self::ReceiveDataError => "Receive Data Error",
            Self::CodeError => "Code Error",
            Self::SynchronizationComplete => "Synchronization Complete",
        }
    }
}


impl Marshal for Link11DataTerminalSetIndicator {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Link11DataTerminalSetIndicator {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for Link11DataTerminalSetIndicator {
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
        let original = Link11DataTerminalSetIndicator::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Link11DataTerminalSetIndicator::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Link11DataTerminalSetIndicator::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Link11DataTerminalSetIndicator::NoStatement);
    }
}
