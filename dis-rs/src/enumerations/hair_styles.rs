use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Hair Styles [UID 640] (SISO-REF-010 uid 640)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum HairStyles {
    #[default]
    NoHairBald = 0,
    BuzzCut = 1,
    MilitaryCrew = 2,
    ShortHair = 3,
    MediumHair = 4,
    ShoulderLength = 5,
    LongHair = 6,
}

impl HairStyles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoHairBald),
            1 => Some(Self::BuzzCut),
            2 => Some(Self::MilitaryCrew),
            3 => Some(Self::ShortHair),
            4 => Some(Self::MediumHair),
            5 => Some(Self::ShoulderLength),
            6 => Some(Self::LongHair),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoHairBald => "No Hair/Bald",
            Self::BuzzCut => "Buzz Cut",
            Self::MilitaryCrew => "Military Crew",
            Self::ShortHair => "Short Hair",
            Self::MediumHair => "Medium Hair",
            Self::ShoulderLength => "Shoulder Length",
            Self::LongHair => "Long Hair",
        }
    }
}


impl Marshal for HairStyles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for HairStyles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoHairBald))
    }
}

impl PduSize for HairStyles {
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
        let original = HairStyles::NoHairBald;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = HairStyles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = HairStyles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, HairStyles::NoHairBald);
    }
}
