use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Aggregate State-Aggregate State [UID 204] (SISO-REF-010 uid 204)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AggregateStateAggregateState {
    #[default]
    Other = 0,
    Aggregated = 1,
    Disaggregated = 2,
    FullyDisaggregated = 3,
    PseudoDisaggregated = 4,
    PartiallyDisaggregated = 5,
}

impl AggregateStateAggregateState {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Aggregated),
            2 => Some(Self::Disaggregated),
            3 => Some(Self::FullyDisaggregated),
            4 => Some(Self::PseudoDisaggregated),
            5 => Some(Self::PartiallyDisaggregated),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Aggregated => "Aggregated",
            Self::Disaggregated => "Disaggregated",
            Self::FullyDisaggregated => "Fully disaggregated",
            Self::PseudoDisaggregated => "Pseudo-disaggregated",
            Self::PartiallyDisaggregated => "Partially-disaggregated",
        }
    }
}


impl Marshal for AggregateStateAggregateState {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AggregateStateAggregateState {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for AggregateStateAggregateState {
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
        let original = AggregateStateAggregateState::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AggregateStateAggregateState::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AggregateStateAggregateState::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AggregateStateAggregateState::Other);
    }
}
