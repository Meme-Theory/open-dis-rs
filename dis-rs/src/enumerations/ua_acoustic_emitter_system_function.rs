use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// UA-Acoustic Emitter System Function [UID 145] (SISO-REF-010 uid 145)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum UaAcousticEmitterSystemFunction {
    #[default]
    Other = 0,
    PlatformSearchDetectTrack = 1,
    Navigation = 2,
    MineHunting = 3,
    WeaponSearchDetectTrackDetect = 4,
}

impl UaAcousticEmitterSystemFunction {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::PlatformSearchDetectTrack),
            2 => Some(Self::Navigation),
            3 => Some(Self::MineHunting),
            4 => Some(Self::WeaponSearchDetectTrackDetect),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::PlatformSearchDetectTrack => "Platform search/detect/track",
            Self::Navigation => "Navigation",
            Self::MineHunting => "Mine hunting",
            Self::WeaponSearchDetectTrackDetect => "Weapon search/detect/track/detect",
        }
    }
}


impl Marshal for UaAcousticEmitterSystemFunction {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for UaAcousticEmitterSystemFunction {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for UaAcousticEmitterSystemFunction {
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
        let original = UaAcousticEmitterSystemFunction::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = UaAcousticEmitterSystemFunction::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = UaAcousticEmitterSystemFunction::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, UaAcousticEmitterSystemFunction::Other);
    }
}
