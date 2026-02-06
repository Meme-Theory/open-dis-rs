use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// TCAS/ACAS Software Version [UID 343] (SISO-REF-010 uid 343)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TcasAcasSoftwareVersion {
    #[default]
    NoStatement = 0,
    _602 = 1,
    _70 = 2,
}

impl TcasAcasSoftwareVersion {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::_602),
            2 => Some(Self::_70),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::_602 => "6.0.2",
            Self::_70 => "7.0",
        }
    }
}


impl Marshal for TcasAcasSoftwareVersion {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TcasAcasSoftwareVersion {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for TcasAcasSoftwareVersion {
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
        let original = TcasAcasSoftwareVersion::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TcasAcasSoftwareVersion::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TcasAcasSoftwareVersion::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TcasAcasSoftwareVersion::NoStatement);
    }
}
