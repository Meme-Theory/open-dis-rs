use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Encryption Type [UID 684] (SISO-REF-010 uid 684)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberEncryptionType {
    #[default]
    NotEncrypted = 1,
    Des = 2,
    TripleDes = 3,
    Rsa = 4,
    Aes = 5,
    Twofish = 6,
}

impl CyberEncryptionType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::NotEncrypted),
            2 => Some(Self::Des),
            3 => Some(Self::TripleDes),
            4 => Some(Self::Rsa),
            5 => Some(Self::Aes),
            6 => Some(Self::Twofish),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotEncrypted => "Not Encrypted",
            Self::Des => "DES",
            Self::TripleDes => "Triple DES",
            Self::Rsa => "RSA",
            Self::Aes => "AES",
            Self::Twofish => "Twofish",
        }
    }
}


impl Marshal for CyberEncryptionType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberEncryptionType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotEncrypted))
    }
}

impl PduSize for CyberEncryptionType {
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
        let original = CyberEncryptionType::NotEncrypted;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberEncryptionType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberEncryptionType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberEncryptionType::NotEncrypted);
    }
}
