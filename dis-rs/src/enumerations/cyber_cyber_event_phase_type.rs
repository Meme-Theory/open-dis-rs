use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Cyber Event Phase Type [UID 679] (SISO-REF-010 uid 679)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberCyberEventPhaseType {
    #[default]
    Start = 1,
    Suspend = 2,
    Continue = 3,
    ContinueWithChanges = 4,
    End = 5,
    Cancel = 6,
}

impl CyberCyberEventPhaseType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Start),
            2 => Some(Self::Suspend),
            3 => Some(Self::Continue),
            4 => Some(Self::ContinueWithChanges),
            5 => Some(Self::End),
            6 => Some(Self::Cancel),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Start => "Start",
            Self::Suspend => "Suspend",
            Self::Continue => "Continue",
            Self::ContinueWithChanges => "Continue With Changes",
            Self::End => "End",
            Self::Cancel => "Cancel",
        }
    }
}


impl Marshal for CyberCyberEventPhaseType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberCyberEventPhaseType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Start))
    }
}

impl PduSize for CyberCyberEventPhaseType {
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
        let original = CyberCyberEventPhaseType::Start;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberCyberEventPhaseType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberCyberEventPhaseType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberCyberEventPhaseType::Start);
    }
}
