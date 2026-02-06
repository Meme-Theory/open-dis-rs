use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Aggregate State-Aggregate Kind [UID 206] (SISO-REF-010 uid 206)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AggregateStateAggregateKind {
    #[default]
    Other = 0,
    MilitaryHierarchy = 1,
    CommonType = 2,
    CommonMission = 3,
    SimilarCapabilities = 4,
    CommonLocation = 5,
}

impl AggregateStateAggregateKind {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::MilitaryHierarchy),
            2 => Some(Self::CommonType),
            3 => Some(Self::CommonMission),
            4 => Some(Self::SimilarCapabilities),
            5 => Some(Self::CommonLocation),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::MilitaryHierarchy => "Military Hierarchy",
            Self::CommonType => "Common Type",
            Self::CommonMission => "Common Mission",
            Self::SimilarCapabilities => "Similar Capabilities",
            Self::CommonLocation => "Common Location",
        }
    }
}


impl Marshal for AggregateStateAggregateKind {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AggregateStateAggregateKind {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for AggregateStateAggregateKind {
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
        let original = AggregateStateAggregateKind::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AggregateStateAggregateKind::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AggregateStateAggregateKind::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AggregateStateAggregateKind::Other);
    }
}
