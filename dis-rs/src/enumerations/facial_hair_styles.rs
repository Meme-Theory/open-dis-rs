use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Facial Hair Styles [UID 641] (SISO-REF-010 uid 641)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FacialHairStyles {
    #[default]
    None = 0,
    Stubble = 1,
    Mustache = 2,
    Goatee = 3,
    FullBeardShort = 4,
    FullBeardLong = 5,
    FullBeardLongBraided = 6,
}

impl FacialHairStyles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::Stubble),
            2 => Some(Self::Mustache),
            3 => Some(Self::Goatee),
            4 => Some(Self::FullBeardShort),
            5 => Some(Self::FullBeardLong),
            6 => Some(Self::FullBeardLongBraided),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Stubble => "Stubble",
            Self::Mustache => "Mustache",
            Self::Goatee => "Goatee",
            Self::FullBeardShort => "Full Beard, Short",
            Self::FullBeardLong => "Full Beard, Long",
            Self::FullBeardLongBraided => "Full Beard, Long Braided",
        }
    }
}


impl Marshal for FacialHairStyles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for FacialHairStyles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for FacialHairStyles {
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
        let original = FacialHairStyles::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = FacialHairStyles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = FacialHairStyles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, FacialHairStyles::None);
    }
}
