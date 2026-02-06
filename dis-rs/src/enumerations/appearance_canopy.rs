use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-Canopy [UID 387] (SISO-REF-010 uid 387)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceCanopy {
    #[default]
    NotApplicable = 0,
    SingleCanopySingleTroopDoorClosed = 1,
    FrontAndRearCanopyLeftAndRightTroopDoorClosed = 2,
    FrontCanopyLeftTroopDoorOpen = 3,
    SingleCanopySingleTroopDoorOpen = 4,
    RearCanopyRightTroopDoorOpen = 5,
    FrontAndRearCanopyLeftAndRightTroopDoorOpen = 6,
}

impl AppearanceCanopy {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotApplicable),
            1 => Some(Self::SingleCanopySingleTroopDoorClosed),
            2 => Some(Self::FrontAndRearCanopyLeftAndRightTroopDoorClosed),
            3 => Some(Self::FrontCanopyLeftTroopDoorOpen),
            4 => Some(Self::SingleCanopySingleTroopDoorOpen),
            5 => Some(Self::RearCanopyRightTroopDoorOpen),
            6 => Some(Self::FrontAndRearCanopyLeftAndRightTroopDoorOpen),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotApplicable => "Not Applicable",
            Self::SingleCanopySingleTroopDoorClosed => "Single Canopy/Single Troop Door Closed",
            Self::FrontAndRearCanopyLeftAndRightTroopDoorClosed => "Front and Rear Canopy/Left and Right Troop Door Closed",
            Self::FrontCanopyLeftTroopDoorOpen => "Front Canopy/Left Troop Door Open",
            Self::SingleCanopySingleTroopDoorOpen => "Single Canopy/Single Troop Door Open",
            Self::RearCanopyRightTroopDoorOpen => "Rear Canopy/Right Troop Door Open",
            Self::FrontAndRearCanopyLeftAndRightTroopDoorOpen => "Front and Rear Canopy/Left and Right Troop Door Open",
        }
    }
}


impl Marshal for AppearanceCanopy {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceCanopy {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotApplicable))
    }
}

impl PduSize for AppearanceCanopy {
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
        let original = AppearanceCanopy::NotApplicable;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceCanopy::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceCanopy::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceCanopy::NotApplicable);
    }
}
