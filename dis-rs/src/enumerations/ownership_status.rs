use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Ownership Status [UID 332] (SISO-REF-010 uid 332)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum OwnershipStatus {
    #[default]
    Other = 0,
    NewOwner = 1,
    OwnershipQueryResponse = 2,
    OwnershipConflict = 3,
    LocalEntityCancelledAutoResolveConflict = 4,
    LocalEntityCancelledManualResolveConflict = 5,
    LocalEntityCancelledRemoveEntityToReceived = 6,
}

impl OwnershipStatus {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::NewOwner),
            2 => Some(Self::OwnershipQueryResponse),
            3 => Some(Self::OwnershipConflict),
            4 => Some(Self::LocalEntityCancelledAutoResolveConflict),
            5 => Some(Self::LocalEntityCancelledManualResolveConflict),
            6 => Some(Self::LocalEntityCancelledRemoveEntityToReceived),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::NewOwner => "New Owner",
            Self::OwnershipQueryResponse => "Ownership Query Response",
            Self::OwnershipConflict => "Ownership Conflict",
            Self::LocalEntityCancelledAutoResolveConflict => "Local Entity Cancelled - Auto Resolve Conflict",
            Self::LocalEntityCancelledManualResolveConflict => "Local Entity Cancelled - Manual Resolve Conflict",
            Self::LocalEntityCancelledRemoveEntityToReceived => "Local Entity Cancelled - Remove Entity TO Received",
        }
    }
}


impl Marshal for OwnershipStatus {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for OwnershipStatus {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for OwnershipStatus {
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
        let original = OwnershipStatus::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = OwnershipStatus::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = OwnershipStatus::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, OwnershipStatus::Other);
    }
}
