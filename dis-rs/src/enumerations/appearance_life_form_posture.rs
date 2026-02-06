use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-Life Form Posture [UID 392] (SISO-REF-010 uid 392)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceLifeFormPosture {
    #[default]
    NotSpecified = 0,
    UprightStandingStill = 1,
    UprightWalking = 2,
    UprightRunning = 3,
    Kneeling = 4,
    Prone = 5,
    Crawling = 6,
    Swimming = 7,
    Parachuting = 8,
    Jumping = 9,
    Sitting = 10,
    Squatting = 11,
    Crouching = 12,
    Wading = 13,
    Surrender = 14,
    Detained = 15,
}

impl AppearanceLifeFormPosture {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotSpecified),
            1 => Some(Self::UprightStandingStill),
            2 => Some(Self::UprightWalking),
            3 => Some(Self::UprightRunning),
            4 => Some(Self::Kneeling),
            5 => Some(Self::Prone),
            6 => Some(Self::Crawling),
            7 => Some(Self::Swimming),
            8 => Some(Self::Parachuting),
            9 => Some(Self::Jumping),
            10 => Some(Self::Sitting),
            11 => Some(Self::Squatting),
            12 => Some(Self::Crouching),
            13 => Some(Self::Wading),
            14 => Some(Self::Surrender),
            15 => Some(Self::Detained),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotSpecified => "Not Specified",
            Self::UprightStandingStill => "Upright, Standing Still",
            Self::UprightWalking => "Upright, Walking",
            Self::UprightRunning => "Upright, Running",
            Self::Kneeling => "Kneeling",
            Self::Prone => "Prone",
            Self::Crawling => "Crawling",
            Self::Swimming => "Swimming",
            Self::Parachuting => "Parachuting",
            Self::Jumping => "Jumping",
            Self::Sitting => "Sitting",
            Self::Squatting => "Squatting",
            Self::Crouching => "Crouching",
            Self::Wading => "Wading",
            Self::Surrender => "Surrender",
            Self::Detained => "Detained",
        }
    }
}


impl Marshal for AppearanceLifeFormPosture {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceLifeFormPosture {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotSpecified))
    }
}

impl PduSize for AppearanceLifeFormPosture {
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
        let original = AppearanceLifeFormPosture::NotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceLifeFormPosture::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceLifeFormPosture::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceLifeFormPosture::NotSpecified);
    }
}
