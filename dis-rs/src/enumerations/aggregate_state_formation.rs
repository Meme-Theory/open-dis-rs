use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Aggregate State-Formation [UID 205] (SISO-REF-010 uid 205)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AggregateStateFormation {
    #[default]
    Other = 0,
    Assembly = 1,
    Vee = 2,
    Wedge = 3,
    Line = 4,
    Column = 5,
}

impl AggregateStateFormation {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Assembly),
            2 => Some(Self::Vee),
            3 => Some(Self::Wedge),
            4 => Some(Self::Line),
            5 => Some(Self::Column),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Assembly => "Assembly",
            Self::Vee => "Vee",
            Self::Wedge => "Wedge",
            Self::Line => "Line",
            Self::Column => "Column",
        }
    }
}


impl Marshal for AggregateStateFormation {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AggregateStateFormation {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for AggregateStateFormation {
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
        let original = AggregateStateFormation::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AggregateStateFormation::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AggregateStateFormation::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AggregateStateFormation::Other);
    }
}
