use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Time Type Source [UID 367] (SISO-REF-010 uid 367)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TimeTypeSource {
    #[default]
    ComputeLocally = 0,
    EvenSecond = 1,
    OddSecond = 2,
}

impl TimeTypeSource {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::ComputeLocally),
            1 => Some(Self::EvenSecond),
            2 => Some(Self::OddSecond),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::ComputeLocally => "Compute Locally",
            Self::EvenSecond => "Even Second",
            Self::OddSecond => "Odd Second",
        }
    }
}


impl Marshal for TimeTypeSource {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TimeTypeSource {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::ComputeLocally))
    }
}

impl PduSize for TimeTypeSource {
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
        let original = TimeTypeSource::ComputeLocally;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TimeTypeSource::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TimeTypeSource::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TimeTypeSource::ComputeLocally);
    }
}
