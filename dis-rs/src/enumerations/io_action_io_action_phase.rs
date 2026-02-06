use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IO Action-IO Action Phase [UID 288] (SISO-REF-010 uid 288)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IoActionIoActionPhase {
    #[default]
    NoStatement = 0,
    StartAttackProfile = 1,
    EndAttackProfile = 2,
    ContinueAttackProfileWithChanges = 3,
    StartAttackEffects = 4,
    EndAttackedEffects = 5,
    ContinueAttackEffectsWithChanges = 6,
}

impl IoActionIoActionPhase {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::StartAttackProfile),
            2 => Some(Self::EndAttackProfile),
            3 => Some(Self::ContinueAttackProfileWithChanges),
            4 => Some(Self::StartAttackEffects),
            5 => Some(Self::EndAttackedEffects),
            6 => Some(Self::ContinueAttackEffectsWithChanges),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::StartAttackProfile => "Start Attack Profile",
            Self::EndAttackProfile => "End Attack Profile",
            Self::ContinueAttackProfileWithChanges => "Continue Attack Profile with Changes",
            Self::StartAttackEffects => "Start Attack Effects",
            Self::EndAttackedEffects => "End Attacked Effects",
            Self::ContinueAttackEffectsWithChanges => "Continue Attack Effects with Changes",
        }
    }
}


impl Marshal for IoActionIoActionPhase {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IoActionIoActionPhase {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for IoActionIoActionPhase {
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
        let original = IoActionIoActionPhase::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IoActionIoActionPhase::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IoActionIoActionPhase::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IoActionIoActionPhase::NoStatement);
    }
}
