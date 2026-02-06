use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Entity Association-Physical Connection Type [UID 324] (SISO-REF-010 uid 324)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EntityAssociationPhysicalConnectionType {
    #[default]
    NotSpecified = 0,
    AttachedDirectlyToSurface = 1,
    CableWire = 2,
    Rope = 3,
    Chain = 4,
    PowerLine = 5,
    TelephoneLine = 6,
    CableLine = 7,
    RefuelingDrogue = 8,
    RefuelingBoom = 9,
    Handcuffs = 10,
    InContactWith = 11,
    FastRope = 12,
}

impl EntityAssociationPhysicalConnectionType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotSpecified),
            1 => Some(Self::AttachedDirectlyToSurface),
            2 => Some(Self::CableWire),
            3 => Some(Self::Rope),
            4 => Some(Self::Chain),
            5 => Some(Self::PowerLine),
            6 => Some(Self::TelephoneLine),
            7 => Some(Self::CableLine),
            8 => Some(Self::RefuelingDrogue),
            9 => Some(Self::RefuelingBoom),
            10 => Some(Self::Handcuffs),
            11 => Some(Self::InContactWith),
            12 => Some(Self::FastRope),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotSpecified => "Not Specified",
            Self::AttachedDirectlyToSurface => "Attached Directly to Surface",
            Self::CableWire => "Cable Wire",
            Self::Rope => "Rope",
            Self::Chain => "Chain",
            Self::PowerLine => "Power Line",
            Self::TelephoneLine => "Telephone Line",
            Self::CableLine => "Cable Line",
            Self::RefuelingDrogue => "Refueling Drogue",
            Self::RefuelingBoom => "Refueling Boom",
            Self::Handcuffs => "Handcuffs",
            Self::InContactWith => "In Contact With",
            Self::FastRope => "Fast Rope",
        }
    }
}


impl Marshal for EntityAssociationPhysicalConnectionType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EntityAssociationPhysicalConnectionType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotSpecified))
    }
}

impl PduSize for EntityAssociationPhysicalConnectionType {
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
        let original = EntityAssociationPhysicalConnectionType::NotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EntityAssociationPhysicalConnectionType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EntityAssociationPhysicalConnectionType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EntityAssociationPhysicalConnectionType::NotSpecified);
    }
}
