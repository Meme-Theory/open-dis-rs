use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Minefield-Sensor Types-Multispectral [UID 201] (SISO-REF-010 uid 201)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MinefieldSensorTypesMultispectral {
    #[default]
    Generic = 0,
}

impl MinefieldSensorTypesMultispectral {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Generic),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Generic => "Generic",
        }
    }
}


impl Marshal for MinefieldSensorTypesMultispectral {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for MinefieldSensorTypesMultispectral {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Generic))
    }
}

impl PduSize for MinefieldSensorTypesMultispectral {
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
        let original = MinefieldSensorTypesMultispectral::Generic;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = MinefieldSensorTypesMultispectral::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = MinefieldSensorTypesMultispectral::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, MinefieldSensorTypesMultispectral::Generic);
    }
}
