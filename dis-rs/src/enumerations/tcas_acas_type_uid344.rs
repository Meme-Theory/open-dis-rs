use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// TCAS/ACAS Type [UID 344] (SISO-REF-010 uid 344)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TcasAcasTypeUid344 {
    #[default]
    NoStatement = 0,
    AcasI = 1,
    AcasIi = 2,
}

impl TcasAcasTypeUid344 {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::AcasI),
            2 => Some(Self::AcasIi),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::AcasI => "ACAS I",
            Self::AcasIi => "ACAS II",
        }
    }
}


impl Marshal for TcasAcasTypeUid344 {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TcasAcasTypeUid344 {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for TcasAcasTypeUid344 {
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
        let original = TcasAcasTypeUid344::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TcasAcasTypeUid344::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TcasAcasTypeUid344::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TcasAcasTypeUid344::NoStatement);
    }
}
