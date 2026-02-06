use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Mode S Interrogator Status Transmit State [UID 347] (SISO-REF-010 uid 347)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ModeSInterrogatorStatusTransmitState {
    #[default]
    NoStatement = 0,
    RollCall = 1,
    AllCall = 2,
    LockoutOverride = 3,
    TemporaryLockout = 4,
    IntermittentLockout = 5,
}

impl ModeSInterrogatorStatusTransmitState {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::RollCall),
            2 => Some(Self::AllCall),
            3 => Some(Self::LockoutOverride),
            4 => Some(Self::TemporaryLockout),
            5 => Some(Self::IntermittentLockout),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::RollCall => "Roll-Call",
            Self::AllCall => "All Call",
            Self::LockoutOverride => "Lockout Override",
            Self::TemporaryLockout => "Temporary Lockout",
            Self::IntermittentLockout => "Intermittent Lockout",
        }
    }
}


impl Marshal for ModeSInterrogatorStatusTransmitState {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ModeSInterrogatorStatusTransmitState {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for ModeSInterrogatorStatusTransmitState {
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
        let original = ModeSInterrogatorStatusTransmitState::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ModeSInterrogatorStatusTransmitState::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ModeSInterrogatorStatusTransmitState::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ModeSInterrogatorStatusTransmitState::NoStatement);
    }
}
