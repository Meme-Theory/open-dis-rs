use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Entity Association-Association Status [UID 319] (SISO-REF-010 uid 319)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EntityAssociationAssociationStatus {
    #[default]
    NotSpecified = 0,
    PhysicalAssociation = 1,
    FunctionalAssociation = 2,
    AssociationBroken = 3,
    PhysicalAssociation2 = 4,
    FunctionalAssociation2 = 5,
    FunctionalAssociation3 = 6,
}

impl EntityAssociationAssociationStatus {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotSpecified),
            1 => Some(Self::PhysicalAssociation),
            2 => Some(Self::FunctionalAssociation),
            3 => Some(Self::AssociationBroken),
            4 => Some(Self::PhysicalAssociation2),
            5 => Some(Self::FunctionalAssociation2),
            6 => Some(Self::FunctionalAssociation3),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotSpecified => "Not Specified",
            Self::PhysicalAssociation => "Physical Association (General/Object 1)",
            Self::FunctionalAssociation => "Functional Association (General)",
            Self::AssociationBroken => "Association Broken",
            Self::PhysicalAssociation2 => "Physical Association (Object 2)",
            Self::FunctionalAssociation2 => "Functional Association (Object 1)",
            Self::FunctionalAssociation3 => "Functional Association (Object 2)",
        }
    }
}


impl Marshal for EntityAssociationAssociationStatus {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EntityAssociationAssociationStatus {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotSpecified))
    }
}

impl PduSize for EntityAssociationAssociationStatus {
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
        let original = EntityAssociationAssociationStatus::NotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EntityAssociationAssociationStatus::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EntityAssociationAssociationStatus::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EntityAssociationAssociationStatus::NotSpecified);
    }
}
