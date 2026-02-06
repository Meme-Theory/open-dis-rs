use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Receiver-Receiver State [UID 179] (SISO-REF-010 uid 179)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ReceiverReceiverState {
    #[default]
    Off = 0,
    OnButNotReceiving = 1,
    OnAndReceiving = 2,
}

impl ReceiverReceiverState {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Off),
            1 => Some(Self::OnButNotReceiving),
            2 => Some(Self::OnAndReceiving),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::OnButNotReceiving => "On but not receiving",
            Self::OnAndReceiving => "On and receiving",
        }
    }
}


impl Marshal for ReceiverReceiverState {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ReceiverReceiverState {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Off))
    }
}

impl PduSize for ReceiverReceiverState {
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
        let original = ReceiverReceiverState::Off;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ReceiverReceiverState::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ReceiverReceiverState::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ReceiverReceiverState::Off);
    }
}
