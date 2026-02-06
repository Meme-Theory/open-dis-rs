use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Action Response-Request Status [UID 72] (SISO-REF-010 uid 72)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ActionResponseRequestStatus {
    #[default]
    Other = 0,
    Pending = 1,
    Executing = 2,
    PartiallyComplete = 3,
    Complete = 4,
    RequestRejected = 5,
    RetransmitRequestNow = 6,
    RetransmitRequestLater = 7,
    InvalidTimeParameters = 8,
    SimulationTimeExceeded = 9,
    RequestDone = 10,
    TaccsfLosReplyType1 = 100,
    TaccsfLosReplyType2 = 101,
    JoinExerciseRequestRejected = 201,
}

impl ActionResponseRequestStatus {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Pending),
            2 => Some(Self::Executing),
            3 => Some(Self::PartiallyComplete),
            4 => Some(Self::Complete),
            5 => Some(Self::RequestRejected),
            6 => Some(Self::RetransmitRequestNow),
            7 => Some(Self::RetransmitRequestLater),
            8 => Some(Self::InvalidTimeParameters),
            9 => Some(Self::SimulationTimeExceeded),
            10 => Some(Self::RequestDone),
            100 => Some(Self::TaccsfLosReplyType1),
            101 => Some(Self::TaccsfLosReplyType2),
            201 => Some(Self::JoinExerciseRequestRejected),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Pending => "Pending",
            Self::Executing => "Executing",
            Self::PartiallyComplete => "Partially Complete",
            Self::Complete => "Complete",
            Self::RequestRejected => "Request rejected",
            Self::RetransmitRequestNow => "Retransmit request now",
            Self::RetransmitRequestLater => "Retransmit request later",
            Self::InvalidTimeParameters => "Invalid time parameters",
            Self::SimulationTimeExceeded => "Simulation time exceeded",
            Self::RequestDone => "Request done",
            Self::TaccsfLosReplyType1 => "TACCSF LOS Reply-Type 1",
            Self::TaccsfLosReplyType2 => "TACCSF LOS Reply-Type 2",
            Self::JoinExerciseRequestRejected => "Join Exercise Request Rejected",
        }
    }
}


impl Marshal for ActionResponseRequestStatus {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ActionResponseRequestStatus {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for ActionResponseRequestStatus {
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
        let original = ActionResponseRequestStatus::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ActionResponseRequestStatus::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ActionResponseRequestStatus::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ActionResponseRequestStatus::Other);
    }
}
