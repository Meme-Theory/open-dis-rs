use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Shape Coverage [UID 713] (SISO-REF-010 uid 713)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ShapeCoverage {
    #[default]
    FullCoverage = 0,
    ProvidingLeftDuplicateRight = 1,
    ProvidingRightDuplicateLeft = 2,
    ProvidingTopDuplicateBottom = 3,
    ProvidingBottomDuplicateTop = 4,
    ProvidingTopOnlyNoBottomFacets = 5,
    ProvidingBottomOnlyNoTopFacets = 6,
}

impl ShapeCoverage {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::FullCoverage),
            1 => Some(Self::ProvidingLeftDuplicateRight),
            2 => Some(Self::ProvidingRightDuplicateLeft),
            3 => Some(Self::ProvidingTopDuplicateBottom),
            4 => Some(Self::ProvidingBottomDuplicateTop),
            5 => Some(Self::ProvidingTopOnlyNoBottomFacets),
            6 => Some(Self::ProvidingBottomOnlyNoTopFacets),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::FullCoverage => "Full Coverage (all facets published)",
            Self::ProvidingLeftDuplicateRight => "Providing Left, Duplicate Right",
            Self::ProvidingRightDuplicateLeft => "Providing Right, Duplicate Left",
            Self::ProvidingTopDuplicateBottom => "Providing Top, Duplicate Bottom",
            Self::ProvidingBottomDuplicateTop => "Providing Bottom, Duplicate Top",
            Self::ProvidingTopOnlyNoBottomFacets => "Providing Top Only, no Bottom facets",
            Self::ProvidingBottomOnlyNoTopFacets => "Providing Bottom Only, no Top facets",
        }
    }
}


impl Marshal for ShapeCoverage {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ShapeCoverage {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::FullCoverage))
    }
}

impl PduSize for ShapeCoverage {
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
        let original = ShapeCoverage::FullCoverage;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ShapeCoverage::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ShapeCoverage::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ShapeCoverage::FullCoverage);
    }
}
