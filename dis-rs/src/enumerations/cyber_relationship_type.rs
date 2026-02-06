use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Relationship Type [UID 695] (SISO-REF-010 uid 695)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberRelationshipType {
    #[default]
    Administers = 1,
    AdministeredBy = 2,
    ComponentOf = 3,
    HasComponent = 4,
    ContainedIn = 5,
    Contains = 6,
    ProvidedBy = 7,
    Provides = 8,
    ResidesOn = 9,
    HasResident = 10,
}

impl CyberRelationshipType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Administers),
            2 => Some(Self::AdministeredBy),
            3 => Some(Self::ComponentOf),
            4 => Some(Self::HasComponent),
            5 => Some(Self::ContainedIn),
            6 => Some(Self::Contains),
            7 => Some(Self::ProvidedBy),
            8 => Some(Self::Provides),
            9 => Some(Self::ResidesOn),
            10 => Some(Self::HasResident),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Administers => "Administers",
            Self::AdministeredBy => "Administered By",
            Self::ComponentOf => "Component Of",
            Self::HasComponent => "Has Component",
            Self::ContainedIn => "Contained In",
            Self::Contains => "Contains",
            Self::ProvidedBy => "Provided By",
            Self::Provides => "Provides",
            Self::ResidesOn => "Resides On",
            Self::HasResident => "Has Resident",
        }
    }
}


impl Marshal for CyberRelationshipType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberRelationshipType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Administers))
    }
}

impl PduSize for CyberRelationshipType {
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
        let original = CyberRelationshipType::Administers;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberRelationshipType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberRelationshipType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberRelationshipType::Administers);
    }
}
