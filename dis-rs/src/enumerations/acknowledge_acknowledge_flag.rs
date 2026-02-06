use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Acknowledge-Acknowledge Flag [UID 69] (SISO-REF-010 uid 69)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AcknowledgeAcknowledgeFlag {
    #[default]
    CreateEntity = 1,
    RemoveEntity = 2,
    StartResume = 3,
    StopFreeze = 4,
    TransferOwnership = 5,
}

impl AcknowledgeAcknowledgeFlag {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::CreateEntity),
            2 => Some(Self::RemoveEntity),
            3 => Some(Self::StartResume),
            4 => Some(Self::StopFreeze),
            5 => Some(Self::TransferOwnership),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::CreateEntity => "Create Entity",
            Self::RemoveEntity => "Remove Entity",
            Self::StartResume => "Start/Resume",
            Self::StopFreeze => "Stop/Freeze",
            Self::TransferOwnership => "Transfer Ownership",
        }
    }
}


impl Marshal for AcknowledgeAcknowledgeFlag {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AcknowledgeAcknowledgeFlag {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::CreateEntity))
    }
}

impl PduSize for AcknowledgeAcknowledgeFlag {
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
        let original = AcknowledgeAcknowledgeFlag::CreateEntity;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = AcknowledgeAcknowledgeFlag::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AcknowledgeAcknowledgeFlag::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AcknowledgeAcknowledgeFlag::CreateEntity);
    }
}
