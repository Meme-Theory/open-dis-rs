use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// TCAS I/II Type [UID 345] (SISO-REF-010 uid 345)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TcasIIiType {
    #[default]
    TcasI = 0,
    TcasIi = 1,
}

impl TcasIIiType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::TcasI),
            1 => Some(Self::TcasIi),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::TcasI => "TCAS I (or No Statement)",
            Self::TcasIi => "TCAS II",
        }
    }
}


impl Marshal for TcasIIiType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TcasIIiType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::TcasI))
    }
}

impl PduSize for TcasIIiType {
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
        let original = TcasIIiType::TcasI;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TcasIIiType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TcasIIiType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TcasIIiType::TcasI);
    }
}
