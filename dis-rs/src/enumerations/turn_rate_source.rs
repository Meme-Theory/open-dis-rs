use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Turn Rate Source [UID 366] (SISO-REF-010 uid 366)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TurnRateSource {
    #[default]
    ComputeLocally = 0,
    LessThan1DegreeTurnOrNotTurning = 1,
    _1DegreeOrGreaterTurnRate = 2,
}

impl TurnRateSource {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::ComputeLocally),
            1 => Some(Self::LessThan1DegreeTurnOrNotTurning),
            2 => Some(Self::_1DegreeOrGreaterTurnRate),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::ComputeLocally => "Compute Locally",
            Self::LessThan1DegreeTurnOrNotTurning => "Less Than 1-Degree Turn or Not Turning",
            Self::_1DegreeOrGreaterTurnRate => "1-Degree or Greater Turn Rate",
        }
    }
}


impl Marshal for TurnRateSource {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TurnRateSource {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::ComputeLocally))
    }
}

impl PduSize for TurnRateSource {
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
        let original = TurnRateSource::ComputeLocally;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TurnRateSource::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TurnRateSource::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TurnRateSource::ComputeLocally);
    }
}
