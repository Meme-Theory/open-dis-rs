use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Style Type [UID 634] (SISO-REF-010 uid 634)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum StyleType {
    #[default]
    None = 0,
    HatStyle = 1,
    TorsoStyle = 2,
    LegStyle = 3,
    FootStyle = 4,
    HandStyle = 5,
    HairStyle = 6,
    FacialHairStyle = 7,
    LeftWristStyle = 8,
    RightWristStyle = 9,
    AnkleStyle = 10,
    WaistStyle = 11,
    NeckStyle = 12,
    MouthStyle = 14,
    EyewearStyle = 15,
}

impl StyleType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::HatStyle),
            2 => Some(Self::TorsoStyle),
            3 => Some(Self::LegStyle),
            4 => Some(Self::FootStyle),
            5 => Some(Self::HandStyle),
            6 => Some(Self::HairStyle),
            7 => Some(Self::FacialHairStyle),
            8 => Some(Self::LeftWristStyle),
            9 => Some(Self::RightWristStyle),
            10 => Some(Self::AnkleStyle),
            11 => Some(Self::WaistStyle),
            12 => Some(Self::NeckStyle),
            14 => Some(Self::MouthStyle),
            15 => Some(Self::EyewearStyle),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::HatStyle => "Hat Style",
            Self::TorsoStyle => "Torso Style",
            Self::LegStyle => "Leg Style",
            Self::FootStyle => "Foot Style",
            Self::HandStyle => "Hand Style",
            Self::HairStyle => "Hair Style",
            Self::FacialHairStyle => "Facial Hair Style",
            Self::LeftWristStyle => "Left Wrist Style",
            Self::RightWristStyle => "Right Wrist Style",
            Self::AnkleStyle => "Ankle Style",
            Self::WaistStyle => "Waist Style",
            Self::NeckStyle => "Neck Style",
            Self::MouthStyle => "Mouth Style",
            Self::EyewearStyle => "Eyewear Style",
        }
    }
}


impl Marshal for StyleType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for StyleType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for StyleType {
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
        let original = StyleType::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = StyleType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = StyleType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, StyleType::None);
    }
}
