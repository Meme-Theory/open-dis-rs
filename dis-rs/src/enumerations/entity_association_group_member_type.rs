use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Entity Association-Group Member Type [UID 321] (SISO-REF-010 uid 321)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EntityAssociationGroupMemberType {
    #[default]
    NotPartOfAGroup = 0,
    GroupLeader = 1,
    GroupMember = 2,
    FormationLeader = 3,
    FormationMember = 4,
    ConvoyLeader = 5,
    ConvoyMember = 6,
}

impl EntityAssociationGroupMemberType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotPartOfAGroup),
            1 => Some(Self::GroupLeader),
            2 => Some(Self::GroupMember),
            3 => Some(Self::FormationLeader),
            4 => Some(Self::FormationMember),
            5 => Some(Self::ConvoyLeader),
            6 => Some(Self::ConvoyMember),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotPartOfAGroup => "Not Part of a Group",
            Self::GroupLeader => "Group Leader",
            Self::GroupMember => "Group Member",
            Self::FormationLeader => "Formation Leader",
            Self::FormationMember => "Formation Member",
            Self::ConvoyLeader => "Convoy Leader",
            Self::ConvoyMember => "Convoy Member",
        }
    }
}


impl Marshal for EntityAssociationGroupMemberType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EntityAssociationGroupMemberType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotPartOfAGroup))
    }
}

impl PduSize for EntityAssociationGroupMemberType {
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
        let original = EntityAssociationGroupMemberType::NotPartOfAGroup;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EntityAssociationGroupMemberType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EntityAssociationGroupMemberType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EntityAssociationGroupMemberType::NotPartOfAGroup);
    }
}
