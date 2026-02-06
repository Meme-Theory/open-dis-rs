use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Service Type [UID 697] (SISO-REF-010 uid 697)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberServiceType {
    #[default]
    Dns = 1,
    Email = 2,
    Web = 3,
    Database = 4,
    File = 5,
    Chat = 6,
    Forum = 7,
    SocialMedia = 8,
    Containerization = 9,
    Virtualization = 10,
    NetworkTime = 11,
}

impl CyberServiceType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Dns),
            2 => Some(Self::Email),
            3 => Some(Self::Web),
            4 => Some(Self::Database),
            5 => Some(Self::File),
            6 => Some(Self::Chat),
            7 => Some(Self::Forum),
            8 => Some(Self::SocialMedia),
            9 => Some(Self::Containerization),
            10 => Some(Self::Virtualization),
            11 => Some(Self::NetworkTime),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Dns => "DNS",
            Self::Email => "Email",
            Self::Web => "Web",
            Self::Database => "Database",
            Self::File => "File",
            Self::Chat => "Chat",
            Self::Forum => "Forum",
            Self::SocialMedia => "Social Media",
            Self::Containerization => "Containerization",
            Self::Virtualization => "Virtualization",
            Self::NetworkTime => "Network Time",
        }
    }
}


impl Marshal for CyberServiceType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberServiceType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Dns))
    }
}

impl PduSize for CyberServiceType {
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
        let original = CyberServiceType::Dns;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberServiceType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberServiceType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberServiceType::Dns);
    }
}
