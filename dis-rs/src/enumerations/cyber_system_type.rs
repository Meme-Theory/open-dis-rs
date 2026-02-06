use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber System Type [UID 698] (SISO-REF-010 uid 698)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberSystemType {
    #[default]
    Generic = 1,
    Scada = 2,
    C2 = 3,
    Ics = 4,
}

impl CyberSystemType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Generic),
            2 => Some(Self::Scada),
            3 => Some(Self::C2),
            4 => Some(Self::Ics),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Generic => "Generic",
            Self::Scada => "SCADA",
            Self::C2 => "C2",
            Self::Ics => "ICS",
        }
    }
}


impl Marshal for CyberSystemType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberSystemType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Generic))
    }
}

impl PduSize for CyberSystemType {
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
        let original = CyberSystemType::Generic;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberSystemType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberSystemType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberSystemType::Generic);
    }
}
