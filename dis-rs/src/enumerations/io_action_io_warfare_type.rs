use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IO Action-IO Warfare Type [UID 285] (SISO-REF-010 uid 285)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IoActionIoWarfareType {
    #[default]
    NoStatement = 0,
    ElectronicWarfare = 1,
    ComputerNetworkOperations = 2,
    PsychologicalOperations = 3,
    MilitaryDeception = 4,
    OperationsSecurity = 5,
    PhysicalAttack = 6,
}

impl IoActionIoWarfareType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::ElectronicWarfare),
            2 => Some(Self::ComputerNetworkOperations),
            3 => Some(Self::PsychologicalOperations),
            4 => Some(Self::MilitaryDeception),
            5 => Some(Self::OperationsSecurity),
            6 => Some(Self::PhysicalAttack),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::ElectronicWarfare => "Electronic Warfare (EW)",
            Self::ComputerNetworkOperations => "Computer Network Operations (CNO)",
            Self::PsychologicalOperations => "Psychological Operations (PSYOPS)",
            Self::MilitaryDeception => "Military Deception (MILDEC)",
            Self::OperationsSecurity => "Operations Security (OPSEC)",
            Self::PhysicalAttack => "Physical Attack",
        }
    }
}


impl Marshal for IoActionIoWarfareType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IoActionIoWarfareType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for IoActionIoWarfareType {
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
        let original = IoActionIoWarfareType::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IoActionIoWarfareType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IoActionIoWarfareType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IoActionIoWarfareType::NoStatement);
    }
}
