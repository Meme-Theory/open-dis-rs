use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Surrogate Group [UID 169] (SISO-REF-010 uid 169)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SurrogateGroup {
    #[default]
    NonSurrogate = 0,
    Nato = 1,
    NonNato = 2,
    RussianAlliance = 3,
    ChineseAlliance = 4,
}

impl SurrogateGroup {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NonSurrogate),
            1 => Some(Self::Nato),
            2 => Some(Self::NonNato),
            3 => Some(Self::RussianAlliance),
            4 => Some(Self::ChineseAlliance),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NonSurrogate => "Non-surrogate",
            Self::Nato => "NATO",
            Self::NonNato => "Non-NATO",
            Self::RussianAlliance => "Russian Alliance",
            Self::ChineseAlliance => "Chinese Alliance",
        }
    }
}


impl Marshal for SurrogateGroup {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SurrogateGroup {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NonSurrogate))
    }
}

impl PduSize for SurrogateGroup {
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
        let original = SurrogateGroup::NonSurrogate;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SurrogateGroup::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SurrogateGroup::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SurrogateGroup::NonSurrogate);
    }
}
