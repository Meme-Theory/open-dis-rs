use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Seamark Category and Color [UID 892] (SISO-REF-010 uid 892)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SeamarkCategoryAndColor {
    #[default]
    Other = 0,
    LateralMark = 1,
    LateralMark2 = 2,
    PreferredChannelMark = 3,
    PreferredChannelMark2 = 4,
    NorthCardinalMark = 5,
    EastCardinalMark = 6,
    SouthCardinalMark = 7,
    WestCardinalMark = 8,
    IsolatedDangerMark = 9,
    SafeWaterMark = 10,
    SpecialPurposeMark = 11,
    EmergencyWreckMark = 12,
}

impl SeamarkCategoryAndColor {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::LateralMark),
            2 => Some(Self::LateralMark2),
            3 => Some(Self::PreferredChannelMark),
            4 => Some(Self::PreferredChannelMark2),
            5 => Some(Self::NorthCardinalMark),
            6 => Some(Self::EastCardinalMark),
            7 => Some(Self::SouthCardinalMark),
            8 => Some(Self::WestCardinalMark),
            9 => Some(Self::IsolatedDangerMark),
            10 => Some(Self::SafeWaterMark),
            11 => Some(Self::SpecialPurposeMark),
            12 => Some(Self::EmergencyWreckMark),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::LateralMark => "Lateral Mark (Red)",
            Self::LateralMark2 => "Lateral Mark (Green)",
            Self::PreferredChannelMark => "Preferred Channel Mark (Red/Green/Red)",
            Self::PreferredChannelMark2 => "Preferred Channel Mark (Green/Red/Green)",
            Self::NorthCardinalMark => "North Cardinal Mark (Black/Yellow)",
            Self::EastCardinalMark => "East Cardinal Mark (Black/Yellow/Black)",
            Self::SouthCardinalMark => "South Cardinal Mark (Yellow/Back)",
            Self::WestCardinalMark => "West Cardinal Mark (Yellow/Black/Yellow)",
            Self::IsolatedDangerMark => "Isolated Danger Mark (Black/Red/Black)",
            Self::SafeWaterMark => "Safe Water Mark (Red/White Stripes)",
            Self::SpecialPurposeMark => "Special Purpose Mark (Yellow)",
            Self::EmergencyWreckMark => "Emergency Wreck Mark (Yellow/Blue Stripes)",
        }
    }
}


impl Marshal for SeamarkCategoryAndColor {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SeamarkCategoryAndColor {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for SeamarkCategoryAndColor {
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
        let original = SeamarkCategoryAndColor::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SeamarkCategoryAndColor::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SeamarkCategoryAndColor::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SeamarkCategoryAndColor::Other);
    }
}
