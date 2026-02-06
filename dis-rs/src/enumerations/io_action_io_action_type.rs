use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IO Action-IO Action Type [UID 287] (SISO-REF-010 uid 287)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IoActionIoActionType {
    #[default]
    NoStatement = 0,
    IoAttackProfileData = 1,
    IoAttackComputedEffects = 2,
    IntentBasedEw = 3,
    IntentBasedEwComputedEffects = 4,
}

impl IoActionIoActionType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::IoAttackProfileData),
            2 => Some(Self::IoAttackComputedEffects),
            3 => Some(Self::IntentBasedEw),
            4 => Some(Self::IntentBasedEwComputedEffects),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::IoAttackProfileData => "IO Attack - Profile Data (Parametrics)",
            Self::IoAttackComputedEffects => "IO Attack - Computed Effects",
            Self::IntentBasedEw => "Intent-Based-EW",
            Self::IntentBasedEwComputedEffects => "Intent-Based-EW - Computed Effects",
        }
    }
}


impl Marshal for IoActionIoActionType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IoActionIoActionType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for IoActionIoActionType {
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
        let original = IoActionIoActionType::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IoActionIoActionType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IoActionIoActionType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IoActionIoActionType::NoStatement);
    }
}
