use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Message Type Identifier [UID 176] (SISO-REF-010 uid 176)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MessageTypeIdentifier {
    #[default]
    JtidsHeaderMessages = 0,
    RttAB = 1,
    RttReply = 2,
    JtidsVoiceCvsd = 3,
    JtidsVoiceLpc10 = 4,
    JtidsVoiceLpc12 = 5,
    JtidsLet = 6,
    Vmf = 7,
}

impl MessageTypeIdentifier {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::JtidsHeaderMessages),
            1 => Some(Self::RttAB),
            2 => Some(Self::RttReply),
            3 => Some(Self::JtidsVoiceCvsd),
            4 => Some(Self::JtidsVoiceLpc10),
            5 => Some(Self::JtidsVoiceLpc12),
            6 => Some(Self::JtidsLet),
            7 => Some(Self::Vmf),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::JtidsHeaderMessages => "JTIDS Header/Messages",
            Self::RttAB => "RTT A/B",
            Self::RttReply => "RTT Reply",
            Self::JtidsVoiceCvsd => "JTIDS Voice CVSD",
            Self::JtidsVoiceLpc10 => "JTIDS Voice LPC10",
            Self::JtidsVoiceLpc12 => "JTIDS Voice LPC12",
            Self::JtidsLet => "JTIDS LET",
            Self::Vmf => "VMF",
        }
    }
}


impl Marshal for MessageTypeIdentifier {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for MessageTypeIdentifier {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::JtidsHeaderMessages))
    }
}

impl PduSize for MessageTypeIdentifier {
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
        let original = MessageTypeIdentifier::JtidsHeaderMessages;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = MessageTypeIdentifier::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = MessageTypeIdentifier::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, MessageTypeIdentifier::JtidsHeaderMessages);
    }
}
