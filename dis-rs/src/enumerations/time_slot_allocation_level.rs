use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Time Slot Allocation Level [UID 172] (SISO-REF-010 uid 172)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TimeSlotAllocationLevel {
    #[default]
    LowFidelityLevel0 = 0,
    LowFidelityLevel1 = 1,
    MediumFidelityLevel2 = 2,
    MediumFidelityLevel3 = 3,
    HighFidelityLevel4 = 4,
}

impl TimeSlotAllocationLevel {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::LowFidelityLevel0),
            1 => Some(Self::LowFidelityLevel1),
            2 => Some(Self::MediumFidelityLevel2),
            3 => Some(Self::MediumFidelityLevel3),
            4 => Some(Self::HighFidelityLevel4),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::LowFidelityLevel0 => "Low Fidelity Level 0",
            Self::LowFidelityLevel1 => "Low Fidelity Level 1",
            Self::MediumFidelityLevel2 => "Medium Fidelity Level 2",
            Self::MediumFidelityLevel3 => "Medium Fidelity Level 3",
            Self::HighFidelityLevel4 => "High Fidelity Level 4",
        }
    }
}


impl Marshal for TimeSlotAllocationLevel {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TimeSlotAllocationLevel {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::LowFidelityLevel0))
    }
}

impl PduSize for TimeSlotAllocationLevel {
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
        let original = TimeSlotAllocationLevel::LowFidelityLevel0;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TimeSlotAllocationLevel::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TimeSlotAllocationLevel::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TimeSlotAllocationLevel::LowFidelityLevel0);
    }
}
