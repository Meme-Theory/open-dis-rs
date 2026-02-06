use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Surface Private Sailboat Subcategories [UID 446] (SISO-REF-010 uid 446)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformSurfacePrivateSailboatSubcategories {
    #[default]
    SmallSailboat = 1,
    MediumSailboat = 2,
    LargeSailboat = 3,
    VeryLargeSailboat = 4,
}

impl PlatformSurfacePrivateSailboatSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::SmallSailboat),
            2 => Some(Self::MediumSailboat),
            3 => Some(Self::LargeSailboat),
            4 => Some(Self::VeryLargeSailboat),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SmallSailboat => "Small Sailboat (up to 26ft/7.9m)",
            Self::MediumSailboat => "Medium Sailboat (up to 39ft/11.9m)",
            Self::LargeSailboat => "Large Sailboat (up to 65ft/19.8m)",
            Self::VeryLargeSailboat => "Very Large Sailboat (greater than 65ft/19.8m)",
        }
    }
}


impl Marshal for PlatformSurfacePrivateSailboatSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformSurfacePrivateSailboatSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::SmallSailboat))
    }
}

impl PduSize for PlatformSurfacePrivateSailboatSubcategories {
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
        let original = PlatformSurfacePrivateSailboatSubcategories::SmallSailboat;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = PlatformSurfacePrivateSailboatSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformSurfacePrivateSailboatSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformSurfacePrivateSailboatSubcategories::SmallSailboat);
    }
}
