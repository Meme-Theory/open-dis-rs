use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Separation VP-Pre-Entity Indicator [UID 283] (SISO-REF-010 uid 283)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SeparationVpPreEntityIndicator {
    #[default]
    NoStatement = 0,
    EntityIdExistedPriorToSeparationWithoutEntityStatePdu = 1,
    EntityIdExistedPriorToSeparationWithEntityStatePduIssued = 2,
    EntityInitiallyCreatedAtSeparationEvent = 3,
}

impl SeparationVpPreEntityIndicator {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::EntityIdExistedPriorToSeparationWithoutEntityStatePdu),
            2 => Some(Self::EntityIdExistedPriorToSeparationWithEntityStatePduIssued),
            3 => Some(Self::EntityInitiallyCreatedAtSeparationEvent),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::EntityIdExistedPriorToSeparationWithoutEntityStatePdu => "Entity ID Existed Prior to Separation without Entity State PDU",
            Self::EntityIdExistedPriorToSeparationWithEntityStatePduIssued => "Entity ID Existed Prior to Separation with Entity State PDU Issued",
            Self::EntityInitiallyCreatedAtSeparationEvent => "Entity Initially Created at Separation Event",
        }
    }
}


impl Marshal for SeparationVpPreEntityIndicator {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SeparationVpPreEntityIndicator {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for SeparationVpPreEntityIndicator {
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
        let original = SeparationVpPreEntityIndicator::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SeparationVpPreEntityIndicator::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SeparationVpPreEntityIndicator::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SeparationVpPreEntityIndicator::NoStatement);
    }
}
