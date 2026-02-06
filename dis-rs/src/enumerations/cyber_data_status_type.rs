use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Data Status Type [UID 681] (SISO-REF-010 uid 681)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberDataStatusType {
    #[default]
    Intact = 1,
    Compromised = 2,
    Corrupted = 3,
    Manipulated = 4,
    NonDecryptable = 5,
    Erased = 6,
}

impl CyberDataStatusType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Intact),
            2 => Some(Self::Compromised),
            3 => Some(Self::Corrupted),
            4 => Some(Self::Manipulated),
            5 => Some(Self::NonDecryptable),
            6 => Some(Self::Erased),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Intact => "Intact",
            Self::Compromised => "Compromised",
            Self::Corrupted => "Corrupted",
            Self::Manipulated => "Manipulated",
            Self::NonDecryptable => "Non Decryptable",
            Self::Erased => "Erased",
        }
    }
}


impl Marshal for CyberDataStatusType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberDataStatusType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Intact))
    }
}

impl PduSize for CyberDataStatusType {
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
        let original = CyberDataStatusType::Intact;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberDataStatusType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberDataStatusType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberDataStatusType::Intact);
    }
}
