use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Crypto Key ID-Crypto Mode [UID 449] (SISO-REF-010 uid 449)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CryptoKeyIdCryptoMode {
    #[default]
    Baseband = 0,
    Diphase = 1,
}

impl CryptoKeyIdCryptoMode {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Baseband),
            1 => Some(Self::Diphase),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Baseband => "Baseband",
            Self::Diphase => "Diphase",
        }
    }
}


impl Marshal for CryptoKeyIdCryptoMode {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CryptoKeyIdCryptoMode {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Baseband))
    }
}

impl PduSize for CryptoKeyIdCryptoMode {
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
        let original = CryptoKeyIdCryptoMode::Baseband;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = CryptoKeyIdCryptoMode::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CryptoKeyIdCryptoMode::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CryptoKeyIdCryptoMode::Baseband);
    }
}
