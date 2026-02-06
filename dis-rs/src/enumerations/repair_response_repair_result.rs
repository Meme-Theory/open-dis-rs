use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Repair Response-Repair Result [UID 65] (SISO-REF-010 uid 65)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum RepairResponseRepairResult {
    #[default]
    Other = 0,
    RepairEnded = 1,
    InvalidRepair = 2,
    RepairInterrupted = 3,
    ServiceCanceledByTheSupplier = 4,
}

impl RepairResponseRepairResult {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::RepairEnded),
            2 => Some(Self::InvalidRepair),
            3 => Some(Self::RepairInterrupted),
            4 => Some(Self::ServiceCanceledByTheSupplier),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "other",
            Self::RepairEnded => "repair ended",
            Self::InvalidRepair => "invalid repair",
            Self::RepairInterrupted => "repair interrupted",
            Self::ServiceCanceledByTheSupplier => "service canceled by the supplier",
        }
    }
}


impl Marshal for RepairResponseRepairResult {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for RepairResponseRepairResult {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for RepairResponseRepairResult {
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
        let original = RepairResponseRepairResult::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = RepairResponseRepairResult::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = RepairResponseRepairResult::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, RepairResponseRepairResult::Other);
    }
}
