use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// SISO-STD-002 Version [UID 736] (SISO-REF-010 uid 736)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SisoStd002Version {
    #[default]
    SisoStd0022006 = 0,
    SisoStd0022021 = 1,
}

impl SisoStd002Version {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::SisoStd0022006),
            1 => Some(Self::SisoStd0022021),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SisoStd0022006 => "SISO-STD-002-2006",
            Self::SisoStd0022021 => "SISO-STD-002-2021",
        }
    }
}


impl Marshal for SisoStd002Version {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SisoStd002Version {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::SisoStd0022006))
    }
}

impl PduSize for SisoStd002Version {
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
        let original = SisoStd002Version::SisoStd0022006;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SisoStd002Version::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SisoStd002Version::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SisoStd002Version::SisoStd0022006);
    }
}
