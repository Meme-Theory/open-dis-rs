use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Link 11/11B Encryption Flag [UID 735] (SISO-REF-010 uid 735)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Link1111bEncryptionFlag {
    #[default]
    NoEncryptionUsed = 0,
    EncryptionUsed = 1,
}

impl Link1111bEncryptionFlag {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoEncryptionUsed),
            1 => Some(Self::EncryptionUsed),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoEncryptionUsed => "No Encryption Used",
            Self::EncryptionUsed => "Encryption Used",
        }
    }
}


impl Marshal for Link1111bEncryptionFlag {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Link1111bEncryptionFlag {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoEncryptionUsed))
    }
}

impl PduSize for Link1111bEncryptionFlag {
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
        let original = Link1111bEncryptionFlag::NoEncryptionUsed;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Link1111bEncryptionFlag::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Link1111bEncryptionFlag::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Link1111bEncryptionFlag::NoEncryptionUsed);
    }
}
