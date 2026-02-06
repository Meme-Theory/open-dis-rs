use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// UA-Scan Pattern [UID 147] (SISO-REF-010 uid 147)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum UaScanPattern {
    #[default]
    ScanPatternNotUsed = 0,
    Conical = 1,
    Helical = 2,
    Raster = 3,
    SectorSearch = 4,
    ContinuousSearch = 5,
}

impl UaScanPattern {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::ScanPatternNotUsed),
            1 => Some(Self::Conical),
            2 => Some(Self::Helical),
            3 => Some(Self::Raster),
            4 => Some(Self::SectorSearch),
            5 => Some(Self::ContinuousSearch),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::ScanPatternNotUsed => "Scan pattern not used",
            Self::Conical => "Conical",
            Self::Helical => "Helical",
            Self::Raster => "Raster",
            Self::SectorSearch => "Sector search",
            Self::ContinuousSearch => "Continuous search",
        }
    }
}


impl Marshal for UaScanPattern {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for UaScanPattern {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::ScanPatternNotUsed))
    }
}

impl PduSize for UaScanPattern {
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
        let original = UaScanPattern::ScanPatternNotUsed;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = UaScanPattern::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = UaScanPattern::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, UaScanPattern::ScanPatternNotUsed);
    }
}
