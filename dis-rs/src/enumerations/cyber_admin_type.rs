use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Admin Type [UID 678] (SISO-REF-010 uid 678)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberAdminType {
    #[default]
    Administration = 1,
    Assessment = 2,
    Collection = 3,
    Configuration = 4,
    Evaluation = 5,
    Forensics = 6,
    Investigation = 7,
    Operations = 8,
    Provisioning = 9,
    Testing = 10,
}

impl CyberAdminType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Administration),
            2 => Some(Self::Assessment),
            3 => Some(Self::Collection),
            4 => Some(Self::Configuration),
            5 => Some(Self::Evaluation),
            6 => Some(Self::Forensics),
            7 => Some(Self::Investigation),
            8 => Some(Self::Operations),
            9 => Some(Self::Provisioning),
            10 => Some(Self::Testing),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Administration => "Administration",
            Self::Assessment => "Assessment",
            Self::Collection => "Collection",
            Self::Configuration => "Configuration",
            Self::Evaluation => "Evaluation",
            Self::Forensics => "Forensics",
            Self::Investigation => "Investigation",
            Self::Operations => "Operations",
            Self::Provisioning => "Provisioning",
            Self::Testing => "Testing",
        }
    }
}


impl Marshal for CyberAdminType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberAdminType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Administration))
    }
}

impl PduSize for CyberAdminType {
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
        let original = CyberAdminType::Administration;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberAdminType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberAdminType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberAdminType::Administration);
    }
}
