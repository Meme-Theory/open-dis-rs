use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Minefield-Sensor Types-Magnetic [UID 197] (SISO-REF-010 uid 197)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MinefieldSensorTypesMagnetic {
    #[default]
    Generic = 0,
    AnPss11 = 1,
    AnPss12 = 2,
    Gstamids = 3,
}

impl MinefieldSensorTypesMagnetic {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Generic),
            1 => Some(Self::AnPss11),
            2 => Some(Self::AnPss12),
            3 => Some(Self::Gstamids),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Generic => "Generic",
            Self::AnPss11 => "AN-PSS-11",
            Self::AnPss12 => "AN-PSS-12",
            Self::Gstamids => "GSTAMIDS",
        }
    }
}


impl Marshal for MinefieldSensorTypesMagnetic {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for MinefieldSensorTypesMagnetic {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Generic))
    }
}

impl PduSize for MinefieldSensorTypesMagnetic {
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
        let original = MinefieldSensorTypesMagnetic::Generic;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = MinefieldSensorTypesMagnetic::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = MinefieldSensorTypesMagnetic::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, MinefieldSensorTypesMagnetic::Generic);
    }
}
