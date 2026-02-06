use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Acknowledge-Response Flag [UID 70] (SISO-REF-010 uid 70)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AcknowledgeResponseFlag {
    #[default]
    Other = 0,
    AbleToComply = 1,
    UnableToComply = 2,
    PendingOperatorAction = 3,
}

impl AcknowledgeResponseFlag {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::AbleToComply),
            2 => Some(Self::UnableToComply),
            3 => Some(Self::PendingOperatorAction),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::AbleToComply => "Able to comply",
            Self::UnableToComply => "Unable to comply",
            Self::PendingOperatorAction => "Pending Operator Action",
        }
    }
}


impl Marshal for AcknowledgeResponseFlag {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AcknowledgeResponseFlag {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for AcknowledgeResponseFlag {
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
        let original = AcknowledgeResponseFlag::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AcknowledgeResponseFlag::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AcknowledgeResponseFlag::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AcknowledgeResponseFlag::Other);
    }
}
