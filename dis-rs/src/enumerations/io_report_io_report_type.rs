use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IO Report-IO Report Type [UID 289] (SISO-REF-010 uid 289)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IoReportIoReportType {
    #[default]
    NoStatement = 0,
    InitialReport = 1,
    UpdateReport = 2,
    FinalReport = 3,
}

impl IoReportIoReportType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::InitialReport),
            2 => Some(Self::UpdateReport),
            3 => Some(Self::FinalReport),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::InitialReport => "Initial Report",
            Self::UpdateReport => "Update Report",
            Self::FinalReport => "Final Report",
        }
    }
}


impl Marshal for IoReportIoReportType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IoReportIoReportType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for IoReportIoReportType {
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
        let original = IoReportIoReportType::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IoReportIoReportType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IoReportIoReportType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IoReportIoReportType::NoStatement);
    }
}
