use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Minefield-Sensor Types [UID 193] (SISO-REF-010 uid 193)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MinefieldSensorTypes {
    #[default]
    Other = 0,
    Optical = 1,
    Flir = 2,
    Radar = 3,
    Magnetic = 4,
    Laser = 5,
    Sonar = 6,
    Physical = 7,
    Multispectral = 8,
}

impl MinefieldSensorTypes {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Optical),
            2 => Some(Self::Flir),
            3 => Some(Self::Radar),
            4 => Some(Self::Magnetic),
            5 => Some(Self::Laser),
            6 => Some(Self::Sonar),
            7 => Some(Self::Physical),
            8 => Some(Self::Multispectral),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Optical => "Optical",
            Self::Flir => "FLIR",
            Self::Radar => "RADAR",
            Self::Magnetic => "Magnetic",
            Self::Laser => "Laser",
            Self::Sonar => "SONAR",
            Self::Physical => "Physical",
            Self::Multispectral => "Multispectral",
        }
    }
}


impl Marshal for MinefieldSensorTypes {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for MinefieldSensorTypes {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for MinefieldSensorTypes {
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
        let original = MinefieldSensorTypes::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = MinefieldSensorTypes::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = MinefieldSensorTypes::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, MinefieldSensorTypes::Other);
    }
}
