use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-NVG Mode [UID 400] (SISO-REF-010 uid 400)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceNvgMode {
    #[default]
    OvertLighting = 0,
    CovertLighting = 1,
}

impl AppearanceNvgMode {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::OvertLighting),
            1 => Some(Self::CovertLighting),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::OvertLighting => "Overt Lighting",
            Self::CovertLighting => "Covert Lighting (Night Vision Goggles)",
        }
    }
}


impl Marshal for AppearanceNvgMode {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceNvgMode {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::OvertLighting))
    }
}

impl PduSize for AppearanceNvgMode {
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
        let original = AppearanceNvgMode::OvertLighting;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceNvgMode::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceNvgMode::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceNvgMode::OvertLighting);
    }
}
