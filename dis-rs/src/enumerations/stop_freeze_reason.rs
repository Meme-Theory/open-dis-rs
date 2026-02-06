use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Stop/Freeze-Reason [UID 67] (SISO-REF-010 uid 67)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum StopFreezeReason {
    #[default]
    Other = 0,
    Recess = 1,
    Termination = 2,
    SystemFailure = 3,
    SecurityViolation = 4,
    EntityReconstitution = 5,
    StopForReset = 6,
    StopForRestart = 7,
    AbortTrainingReturnToTacticalOperations = 8,
}

impl StopFreezeReason {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Recess),
            2 => Some(Self::Termination),
            3 => Some(Self::SystemFailure),
            4 => Some(Self::SecurityViolation),
            5 => Some(Self::EntityReconstitution),
            6 => Some(Self::StopForReset),
            7 => Some(Self::StopForRestart),
            8 => Some(Self::AbortTrainingReturnToTacticalOperations),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Recess => "Recess",
            Self::Termination => "Termination",
            Self::SystemFailure => "System Failure",
            Self::SecurityViolation => "Security Violation",
            Self::EntityReconstitution => "Entity Reconstitution",
            Self::StopForReset => "Stop for reset",
            Self::StopForRestart => "Stop for restart",
            Self::AbortTrainingReturnToTacticalOperations => "Abort Training Return to Tactical Operations",
        }
    }
}


impl Marshal for StopFreezeReason {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for StopFreezeReason {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for StopFreezeReason {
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
        let original = StopFreezeReason::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = StopFreezeReason::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = StopFreezeReason::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, StopFreezeReason::Other);
    }
}
