use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Vertical Reference [UID 53] (SISO-REF-010 uid 53)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum VerticalReference {
    #[default]
    NotUsed = 0,
    NoVerticalAxisDataAppliesToAllAltitudes = 1,
    MeanSeaLevel = 2,
    AboveGroundLevel = 3,
    SeaSurfaceHeightPositiveUp = 4,
    MslPositiveDown = 5,
    SeaSurfaceHeightPositiveDown = 6,
}

impl VerticalReference {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotUsed),
            1 => Some(Self::NoVerticalAxisDataAppliesToAllAltitudes),
            2 => Some(Self::MeanSeaLevel),
            3 => Some(Self::AboveGroundLevel),
            4 => Some(Self::SeaSurfaceHeightPositiveUp),
            5 => Some(Self::MslPositiveDown),
            6 => Some(Self::SeaSurfaceHeightPositiveDown),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotUsed => "Not Used",
            Self::NoVerticalAxisDataAppliesToAllAltitudes => "No vertical axis, data applies to all altitudes",
            Self::MeanSeaLevel => "Mean Sea Level (MSL), positive up",
            Self::AboveGroundLevel => "Above Ground Level (AGL), positive up",
            Self::SeaSurfaceHeightPositiveUp => "Sea Surface Height, positive up",
            Self::MslPositiveDown => "MSL, positive down (depth)",
            Self::SeaSurfaceHeightPositiveDown => "Sea Surface Height, positive down (depth)",
        }
    }
}


impl Marshal for VerticalReference {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for VerticalReference {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotUsed))
    }
}

impl PduSize for VerticalReference {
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
        let original = VerticalReference::NotUsed;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = VerticalReference::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = VerticalReference::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, VerticalReference::NotUsed);
    }
}
