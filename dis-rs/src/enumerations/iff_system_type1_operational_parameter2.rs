use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IFF-System Type 1-Operational Parameter 2 [UID 98] (SISO-REF-010 uid 98)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IffSystemType1OperationalParameter2 {
    #[default]
    NoOperationalParameter2Data = 0,
}

impl IffSystemType1OperationalParameter2 {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoOperationalParameter2Data),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoOperationalParameter2Data => "No Operational Parameter 2 Data",
        }
    }
}


impl Marshal for IffSystemType1OperationalParameter2 {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IffSystemType1OperationalParameter2 {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoOperationalParameter2Data))
    }
}

impl PduSize for IffSystemType1OperationalParameter2 {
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
        let original = IffSystemType1OperationalParameter2::NoOperationalParameter2Data;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IffSystemType1OperationalParameter2::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IffSystemType1OperationalParameter2::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IffSystemType1OperationalParameter2::NoOperationalParameter2Data);
    }
}
