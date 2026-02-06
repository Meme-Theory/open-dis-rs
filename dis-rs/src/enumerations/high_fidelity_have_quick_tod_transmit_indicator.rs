use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// High Fidelity HAVE QUICK-TOD Transmit Indicator [UID 297] (SISO-REF-010 uid 297)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum HighFidelityHaveQuickTodTransmitIndicator {
    #[default]
    NoTodIsBeingTransmitted = 0,
    TodTransmissionInProgress = 1,
}

impl HighFidelityHaveQuickTodTransmitIndicator {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoTodIsBeingTransmitted),
            1 => Some(Self::TodTransmissionInProgress),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoTodIsBeingTransmitted => "No TOD Is Being Transmitted",
            Self::TodTransmissionInProgress => "TOD Transmission in Progress",
        }
    }
}


impl Marshal for HighFidelityHaveQuickTodTransmitIndicator {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for HighFidelityHaveQuickTodTransmitIndicator {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoTodIsBeingTransmitted))
    }
}

impl PduSize for HighFidelityHaveQuickTodTransmitIndicator {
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
        let original = HighFidelityHaveQuickTodTransmitIndicator::NoTodIsBeingTransmitted;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = HighFidelityHaveQuickTodTransmitIndicator::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = HighFidelityHaveQuickTodTransmitIndicator::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, HighFidelityHaveQuickTodTransmitIndicator::NoTodIsBeingTransmitted);
    }
}
