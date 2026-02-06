use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-Environmental Density [UID 395] (SISO-REF-010 uid 395)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceEnvironmentalDensity {
    #[default]
    Clear = 0,
    Hazy = 1,
    Dense = 2,
    VeryDense = 3,
    Opaque = 4,
}

impl AppearanceEnvironmentalDensity {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Clear),
            1 => Some(Self::Hazy),
            2 => Some(Self::Dense),
            3 => Some(Self::VeryDense),
            4 => Some(Self::Opaque),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Clear => "Clear",
            Self::Hazy => "Hazy",
            Self::Dense => "Dense",
            Self::VeryDense => "Very Dense",
            Self::Opaque => "Opaque",
        }
    }
}


impl Marshal for AppearanceEnvironmentalDensity {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceEnvironmentalDensity {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Clear))
    }
}

impl PduSize for AppearanceEnvironmentalDensity {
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
        let original = AppearanceEnvironmentalDensity::Clear;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceEnvironmentalDensity::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceEnvironmentalDensity::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceEnvironmentalDensity::Clear);
    }
}
