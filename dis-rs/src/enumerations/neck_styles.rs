use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Neck Styles [UID 645] (SISO-REF-010 uid 645)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum NeckStyles {
    #[default]
    None = 0,
    MetalChain = 1,
    FancyNecklace = 50,
    ChainRestraint = 100,
    DogTags = 110,
}

impl NeckStyles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::MetalChain),
            50 => Some(Self::FancyNecklace),
            100 => Some(Self::ChainRestraint),
            110 => Some(Self::DogTags),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::MetalChain => "Metal Chain",
            Self::FancyNecklace => "Fancy Necklace",
            Self::ChainRestraint => "Chain Restraint",
            Self::DogTags => "Dog Tags",
        }
    }
}


impl Marshal for NeckStyles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for NeckStyles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for NeckStyles {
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
        let original = NeckStyles::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = NeckStyles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = NeckStyles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, NeckStyles::None);
    }
}
