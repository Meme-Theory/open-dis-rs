use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Duplex [UID 593] (SISO-REF-010 uid 593)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Duplex {
    #[default]
    FullDuplex = 0,
    HalfDuplexDestinationIsReceiveOnly = 1,
    HalfDuplexDestinationIsTransmitOnly = 2,
    HalfDuplex = 3,
}

impl Duplex {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::FullDuplex),
            1 => Some(Self::HalfDuplexDestinationIsReceiveOnly),
            2 => Some(Self::HalfDuplexDestinationIsTransmitOnly),
            3 => Some(Self::HalfDuplex),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::FullDuplex => "Full Duplex",
            Self::HalfDuplexDestinationIsReceiveOnly => "Half Duplex - Destination is Receive Only",
            Self::HalfDuplexDestinationIsTransmitOnly => "Half Duplex - Destination is Transmit Only",
            Self::HalfDuplex => "Half Duplex",
        }
    }
}


impl Marshal for Duplex {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Duplex {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::FullDuplex))
    }
}

impl PduSize for Duplex {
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
        let original = Duplex::FullDuplex;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Duplex::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Duplex::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Duplex::FullDuplex);
    }
}
