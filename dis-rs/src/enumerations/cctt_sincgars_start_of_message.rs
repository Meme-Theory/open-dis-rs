use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// CCTT SINCGARS-Start of Message [UID 170] (SISO-REF-010 uid 170)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CcttSincgarsStartOfMessage {
    #[default]
    NotStartOfMessage = 0,
    StartOfMessage = 1,
}

impl CcttSincgarsStartOfMessage {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotStartOfMessage),
            1 => Some(Self::StartOfMessage),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotStartOfMessage => "Not start of message",
            Self::StartOfMessage => "Start of Message",
        }
    }
}


impl Marshal for CcttSincgarsStartOfMessage {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CcttSincgarsStartOfMessage {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotStartOfMessage))
    }
}

impl PduSize for CcttSincgarsStartOfMessage {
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
        let original = CcttSincgarsStartOfMessage::NotStartOfMessage;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = CcttSincgarsStartOfMessage::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CcttSincgarsStartOfMessage::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CcttSincgarsStartOfMessage::NotStartOfMessage);
    }
}
