use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Message Type [UID 689] (SISO-REF-010 uid 689)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberMessageType {
    #[default]
    Email = 1,
    Chat = 2,
    Text = 3,
    SocialMedia = 4,
}

impl CyberMessageType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Email),
            2 => Some(Self::Chat),
            3 => Some(Self::Text),
            4 => Some(Self::SocialMedia),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Email => "Email",
            Self::Chat => "Chat",
            Self::Text => "Text",
            Self::SocialMedia => "Social Media",
        }
    }
}


impl Marshal for CyberMessageType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberMessageType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Email))
    }
}

impl PduSize for CyberMessageType {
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
        let original = CyberMessageType::Email;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberMessageType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberMessageType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberMessageType::Email);
    }
}
