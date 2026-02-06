use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Physical Association Type Groups [UID 322] (SISO-REF-010 uid 322)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PhysicalAssociationTypeGroups {
    #[default]
    NotSpecified = 0,
    TowedMountedSlingLoad = 1,
    Restrained = 2,
    Mission = 3,
    OtherConnections = 4,
}

impl PhysicalAssociationTypeGroups {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotSpecified),
            1 => Some(Self::TowedMountedSlingLoad),
            2 => Some(Self::Restrained),
            3 => Some(Self::Mission),
            4 => Some(Self::OtherConnections),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotSpecified => "Not Specified",
            Self::TowedMountedSlingLoad => "Towed / Mounted / Sling Load",
            Self::Restrained => "Restrained",
            Self::Mission => "Mission",
            Self::OtherConnections => "Other Connections",
        }
    }
}


impl Marshal for PhysicalAssociationTypeGroups {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PhysicalAssociationTypeGroups {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotSpecified))
    }
}

impl PduSize for PhysicalAssociationTypeGroups {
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
        let original = PhysicalAssociationTypeGroups::NotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PhysicalAssociationTypeGroups::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PhysicalAssociationTypeGroups::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PhysicalAssociationTypeGroups::NotSpecified);
    }
}
