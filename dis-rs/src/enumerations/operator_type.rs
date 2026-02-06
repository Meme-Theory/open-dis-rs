use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Operator Type [UID 594] (SISO-REF-010 uid 594)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum OperatorType {
    #[default]
    Other = 0,
    Pilot = 1,
    Copilot = 2,
    FirstOfficer = 3,
    Driver = 4,
    Loader = 5,
    Gunner = 6,
    Commander = 7,
    DigitalDataDevice = 8,
    CrewObserver = 9,
    AerialRefuelingOfficer = 10,
    AerialRefuelingOfficerInstructor = 11,
    Operator = 12,
}

impl OperatorType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Pilot),
            2 => Some(Self::Copilot),
            3 => Some(Self::FirstOfficer),
            4 => Some(Self::Driver),
            5 => Some(Self::Loader),
            6 => Some(Self::Gunner),
            7 => Some(Self::Commander),
            8 => Some(Self::DigitalDataDevice),
            9 => Some(Self::CrewObserver),
            10 => Some(Self::AerialRefuelingOfficer),
            11 => Some(Self::AerialRefuelingOfficerInstructor),
            12 => Some(Self::Operator),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Pilot => "Pilot",
            Self::Copilot => "Copilot",
            Self::FirstOfficer => "First Officer",
            Self::Driver => "Driver",
            Self::Loader => "Loader",
            Self::Gunner => "Gunner",
            Self::Commander => "Commander",
            Self::DigitalDataDevice => "Digital Data Device",
            Self::CrewObserver => "Crew Observer",
            Self::AerialRefuelingOfficer => "Aerial Refueling Officer (ARO)",
            Self::AerialRefuelingOfficerInstructor => "Aerial Refueling Officer Instructor (AROI)",
            Self::Operator => "Operator",
        }
    }
}


impl Marshal for OperatorType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for OperatorType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for OperatorType {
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
        let original = OperatorType::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = OperatorType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = OperatorType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, OperatorType::Other);
    }
}
