use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Link 11 Message Sub Type [UID 730] (SISO-REF-010 uid 730)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Link11MessageSubType {
    #[default]
    NoStatement = 0,
    Interrogation = 1,
    DataStart = 2,
    Data = 3,
    DataStop = 4,
}

impl Link11MessageSubType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Interrogation),
            2 => Some(Self::DataStart),
            3 => Some(Self::Data),
            4 => Some(Self::DataStop),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::Interrogation => "Interrogation",
            Self::DataStart => "Data Start",
            Self::Data => "Data",
            Self::DataStop => "Data Stop",
        }
    }
}


impl Marshal for Link11MessageSubType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Link11MessageSubType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for Link11MessageSubType {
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
        let original = Link11MessageSubType::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Link11MessageSubType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Link11MessageSubType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Link11MessageSubType::NoStatement);
    }
}
