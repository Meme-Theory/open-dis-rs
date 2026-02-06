use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-Navigation/Position Brightness [UID 398] (SISO-REF-010 uid 398)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceNavigationPositionBrightness {
    #[default]
    Dim = 0,
    Bright = 1,
}

impl AppearanceNavigationPositionBrightness {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Dim),
            1 => Some(Self::Bright),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Dim => "Dim",
            Self::Bright => "Bright",
        }
    }
}


impl Marshal for AppearanceNavigationPositionBrightness {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceNavigationPositionBrightness {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Dim))
    }
}

impl PduSize for AppearanceNavigationPositionBrightness {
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
        let original = AppearanceNavigationPositionBrightness::Dim;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceNavigationPositionBrightness::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceNavigationPositionBrightness::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceNavigationPositionBrightness::Dim);
    }
}
