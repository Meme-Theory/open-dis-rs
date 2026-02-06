use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Mouth Styles [UID 647] (SISO-REF-010 uid 647)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MouthStyles {
    #[default]
    None = 0,
    WheatGrass = 1,
    Cigarette = 2,
    Cigar = 3,
    TobaccoPipe = 4,
    Snorkel = 50,
    ScubaRebreather = 51,
}

impl MouthStyles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::WheatGrass),
            2 => Some(Self::Cigarette),
            3 => Some(Self::Cigar),
            4 => Some(Self::TobaccoPipe),
            50 => Some(Self::Snorkel),
            51 => Some(Self::ScubaRebreather),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::WheatGrass => "Wheat Grass",
            Self::Cigarette => "Cigarette",
            Self::Cigar => "Cigar",
            Self::TobaccoPipe => "Tobacco Pipe",
            Self::Snorkel => "Snorkel",
            Self::ScubaRebreather => "Scuba rebreather",
        }
    }
}


impl Marshal for MouthStyles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for MouthStyles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for MouthStyles {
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
        let original = MouthStyles::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = MouthStyles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = MouthStyles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, MouthStyles::None);
    }
}
