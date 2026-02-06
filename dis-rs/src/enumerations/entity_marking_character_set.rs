use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Entity Marking-Character Set [UID 45] (SISO-REF-010 uid 45)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EntityMarkingCharacterSet {
    #[default]
    Unused = 0,
    Ascii = 1,
    USArmyMarking = 2,
    DigitChevron = 3,
    Utf8 = 4,
}

impl EntityMarkingCharacterSet {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Unused),
            1 => Some(Self::Ascii),
            2 => Some(Self::USArmyMarking),
            3 => Some(Self::DigitChevron),
            4 => Some(Self::Utf8),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Unused => "Unused",
            Self::Ascii => "ASCII",
            Self::USArmyMarking => "U.S. Army Marking",
            Self::DigitChevron => "Digit Chevron",
            Self::Utf8 => "UTF-8",
        }
    }
}


impl Marshal for EntityMarkingCharacterSet {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EntityMarkingCharacterSet {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Unused))
    }
}

impl PduSize for EntityMarkingCharacterSet {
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
        let original = EntityMarkingCharacterSet::Unused;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EntityMarkingCharacterSet::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EntityMarkingCharacterSet::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EntityMarkingCharacterSet::Unused);
    }
}
