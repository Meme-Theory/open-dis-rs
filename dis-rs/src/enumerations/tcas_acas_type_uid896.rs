use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// TCAS/ACAS Type [UID 896] (SISO-REF-010 uid 896)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TcasAcasTypeUid896 {
    #[default]
    NoStatement = 0,
    TcasI = 1,
    TcasIi = 2,
    AcasI = 3,
    AcasIi = 4,
}

impl TcasAcasTypeUid896 {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::TcasI),
            2 => Some(Self::TcasIi),
            3 => Some(Self::AcasI),
            4 => Some(Self::AcasIi),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::TcasI => "TCAS I",
            Self::TcasIi => "TCAS II",
            Self::AcasI => "ACAS I",
            Self::AcasIi => "ACAS II",
        }
    }
}


impl Marshal for TcasAcasTypeUid896 {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TcasAcasTypeUid896 {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for TcasAcasTypeUid896 {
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
        let original = TcasAcasTypeUid896::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TcasAcasTypeUid896::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TcasAcasTypeUid896::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TcasAcasTypeUid896::NoStatement);
    }
}
