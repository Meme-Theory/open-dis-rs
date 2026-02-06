use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Receive Status Reason [UID 203] (SISO-REF-010 uid 203)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ReceiveStatusReason {
    #[default]
    NotSpecified = 0,
    OutOfPropogationRange = 1,
    Occulted = 2,
    Jammed = 3,
    EncryptionMismatch = 4,
}

impl ReceiveStatusReason {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotSpecified),
            1 => Some(Self::OutOfPropogationRange),
            2 => Some(Self::Occulted),
            3 => Some(Self::Jammed),
            4 => Some(Self::EncryptionMismatch),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotSpecified => "Not Specified",
            Self::OutOfPropogationRange => "Out of Propogation Range (Low Power)",
            Self::Occulted => "Occulted",
            Self::Jammed => "Jammed",
            Self::EncryptionMismatch => "Encryption Mismatch",
        }
    }
}


impl Marshal for ReceiveStatusReason {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ReceiveStatusReason {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotSpecified))
    }
}

impl PduSize for ReceiveStatusReason {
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
        let original = ReceiveStatusReason::NotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ReceiveStatusReason::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ReceiveStatusReason::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ReceiveStatusReason::NotSpecified);
    }
}
