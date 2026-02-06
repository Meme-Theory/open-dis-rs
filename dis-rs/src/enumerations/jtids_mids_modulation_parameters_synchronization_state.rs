use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// JTIDS/MIDS Modulation Parameters-Synchronization State [UID 175] (SISO-REF-010 uid 175)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum JtidsMidsModulationParametersSynchronizationState {
    #[default]
    NoStatement = 0,
    InitialNetEntry = 1,
    CoarseSynchronization = 2,
    FineSynchronization = 3,
    SynchronizationMaintenance = 4,
}

impl JtidsMidsModulationParametersSynchronizationState {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::InitialNetEntry),
            2 => Some(Self::CoarseSynchronization),
            3 => Some(Self::FineSynchronization),
            4 => Some(Self::SynchronizationMaintenance),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::InitialNetEntry => "Initial Net Entry",
            Self::CoarseSynchronization => "Coarse Synchronization",
            Self::FineSynchronization => "Fine Synchronization",
            Self::SynchronizationMaintenance => "Synchronization Maintenance",
        }
    }
}


impl Marshal for JtidsMidsModulationParametersSynchronizationState {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for JtidsMidsModulationParametersSynchronizationState {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for JtidsMidsModulationParametersSynchronizationState {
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
        let original = JtidsMidsModulationParametersSynchronizationState::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = JtidsMidsModulationParametersSynchronizationState::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = JtidsMidsModulationParametersSynchronizationState::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, JtidsMidsModulationParametersSynchronizationState::NoStatement);
    }
}
