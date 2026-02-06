use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Minefield Fusing-Fuse Type [UID 422] (SISO-REF-010 uid 422)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MinefieldFusingFuseType {
    #[default]
    NoFuse = 0,
    Other = 1,
    Pressure = 2,
    Magnetic = 3,
    TiltRod = 4,
    Command = 5,
    TripWire = 6,
}

impl MinefieldFusingFuseType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoFuse),
            1 => Some(Self::Other),
            2 => Some(Self::Pressure),
            3 => Some(Self::Magnetic),
            4 => Some(Self::TiltRod),
            5 => Some(Self::Command),
            6 => Some(Self::TripWire),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoFuse => "No Fuse",
            Self::Other => "Other",
            Self::Pressure => "Pressure",
            Self::Magnetic => "Magnetic",
            Self::TiltRod => "Tilt Rod",
            Self::Command => "Command",
            Self::TripWire => "Trip Wire",
        }
    }
}


impl Marshal for MinefieldFusingFuseType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for MinefieldFusingFuseType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoFuse))
    }
}

impl PduSize for MinefieldFusingFuseType {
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
        let original = MinefieldFusingFuseType::NoFuse;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = MinefieldFusingFuseType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = MinefieldFusingFuseType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, MinefieldFusingFuseType::NoFuse);
    }
}
