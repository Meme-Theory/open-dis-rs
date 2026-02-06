use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Manipulation Type [UID 688] (SISO-REF-010 uid 688)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberManipulationType {
    #[default]
    Packet = 1,
    File = 2,
    Database = 3,
}

impl CyberManipulationType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Packet),
            2 => Some(Self::File),
            3 => Some(Self::Database),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Packet => "Packet",
            Self::File => "File",
            Self::Database => "Database",
        }
    }
}


impl Marshal for CyberManipulationType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberManipulationType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Packet))
    }
}

impl PduSize for CyberManipulationType {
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
        let original = CyberManipulationType::Packet;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberManipulationType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberManipulationType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberManipulationType::Packet);
    }
}
