use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Reporting Modifier [UID 772] (SISO-REF-010 uid 772)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ReportingModifier {
    #[default]
    NoChange = 0,
    EmissionNowOn = 1,
    EmissionNowOff = 2,
    BeingJammed = 5,
    NoLongerBeingJammed = 6,
    ReportingDamage = 10,
    NewTracksFound = 20,
    LostTracks = 21,
    NewTracksFixed = 30,
    DroppedTracks = 31,
    ShotTaken = 40,
    SplashTarget = 50,
    MissTarget = 51,
    WeaponsOut = 60,
}

impl ReportingModifier {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoChange),
            1 => Some(Self::EmissionNowOn),
            2 => Some(Self::EmissionNowOff),
            5 => Some(Self::BeingJammed),
            6 => Some(Self::NoLongerBeingJammed),
            10 => Some(Self::ReportingDamage),
            20 => Some(Self::NewTracksFound),
            21 => Some(Self::LostTracks),
            30 => Some(Self::NewTracksFixed),
            31 => Some(Self::DroppedTracks),
            40 => Some(Self::ShotTaken),
            50 => Some(Self::SplashTarget),
            51 => Some(Self::MissTarget),
            60 => Some(Self::WeaponsOut),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoChange => "No Change",
            Self::EmissionNowOn => "Emission Now On",
            Self::EmissionNowOff => "Emission Now Off",
            Self::BeingJammed => "Being Jammed",
            Self::NoLongerBeingJammed => "No Longer Being Jammed",
            Self::ReportingDamage => "Reporting Damage",
            Self::NewTracksFound => "New Tracks Found",
            Self::LostTracks => "Lost Tracks",
            Self::NewTracksFixed => "New Tracks Fixed",
            Self::DroppedTracks => "Dropped Tracks",
            Self::ShotTaken => "Shot Taken",
            Self::SplashTarget => "Splash Target",
            Self::MissTarget => "Miss Target",
            Self::WeaponsOut => "Weapons Out",
        }
    }
}


impl Marshal for ReportingModifier {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ReportingModifier {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoChange))
    }
}

impl PduSize for ReportingModifier {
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
        let original = ReportingModifier::NoChange;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ReportingModifier::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ReportingModifier::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ReportingModifier::NoChange);
    }
}
