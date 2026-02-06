use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Surface Private Motorboat Subcategories [UID 445] (SISO-REF-010 uid 445)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformSurfacePrivateMotorboatSubcategories {
    #[default]
    SmallMotorboat = 1,
    MediumMotorboat = 2,
    LargeMotorboat = 3,
    VeryLargeMotorboat = 4,
}

impl PlatformSurfacePrivateMotorboatSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::SmallMotorboat),
            2 => Some(Self::MediumMotorboat),
            3 => Some(Self::LargeMotorboat),
            4 => Some(Self::VeryLargeMotorboat),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SmallMotorboat => "Small Motorboat (up to 26ft/7.9m)",
            Self::MediumMotorboat => "Medium Motorboat (up to 39ft/11.9m)",
            Self::LargeMotorboat => "Large Motorboat (up to 65ft/19.8m)",
            Self::VeryLargeMotorboat => "Very Large Motorboat (greater than 65ft/19.8m)",
        }
    }
}


impl Marshal for PlatformSurfacePrivateMotorboatSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformSurfacePrivateMotorboatSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::SmallMotorboat))
    }
}

impl PduSize for PlatformSurfacePrivateMotorboatSubcategories {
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
        let original = PlatformSurfacePrivateMotorboatSubcategories::SmallMotorboat;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = PlatformSurfacePrivateMotorboatSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformSurfacePrivateMotorboatSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformSurfacePrivateMotorboatSubcategories::SmallMotorboat);
    }
}
