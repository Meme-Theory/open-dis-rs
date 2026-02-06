use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Surface Human-Powered Watercraft Subcategories [UID 897] (SISO-REF-010 uid 897)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformSurfaceHumanPoweredWatercraftSubcategories {
    #[default]
    Other = 0,
    Rowboat = 1,
    Kayak = 2,
    Canoe = 3,
    StandUpPaddleBoard = 4,
}

impl PlatformSurfaceHumanPoweredWatercraftSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Rowboat),
            2 => Some(Self::Kayak),
            3 => Some(Self::Canoe),
            4 => Some(Self::StandUpPaddleBoard),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Rowboat => "Rowboat",
            Self::Kayak => "Kayak",
            Self::Canoe => "Canoe",
            Self::StandUpPaddleBoard => "Stand Up Paddle Board",
        }
    }
}


impl Marshal for PlatformSurfaceHumanPoweredWatercraftSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformSurfaceHumanPoweredWatercraftSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformSurfaceHumanPoweredWatercraftSubcategories {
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
        let original = PlatformSurfaceHumanPoweredWatercraftSubcategories::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformSurfaceHumanPoweredWatercraftSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformSurfaceHumanPoweredWatercraftSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformSurfaceHumanPoweredWatercraftSubcategories::Other);
    }
}
