use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IO Comms Node Record-Comms Node Type [UID 294] (SISO-REF-010 uid 294)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IoCommsNodeRecordCommsNodeType {
    #[default]
    NoStatement = 0,
    SenderNodeId = 1,
    ReceiverNodeId = 2,
    SenderReceiverNodeId = 3,
}

impl IoCommsNodeRecordCommsNodeType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::SenderNodeId),
            2 => Some(Self::ReceiverNodeId),
            3 => Some(Self::SenderReceiverNodeId),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::SenderNodeId => "Sender Node ID",
            Self::ReceiverNodeId => "Receiver Node ID",
            Self::SenderReceiverNodeId => "Sender/Receiver Node ID",
        }
    }
}


impl Marshal for IoCommsNodeRecordCommsNodeType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IoCommsNodeRecordCommsNodeType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for IoCommsNodeRecordCommsNodeType {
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
        let original = IoCommsNodeRecordCommsNodeType::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IoCommsNodeRecordCommsNodeType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IoCommsNodeRecordCommsNodeType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IoCommsNodeRecordCommsNodeType::NoStatement);
    }
}
