use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Minefield-Sensor Types-RADAR [UID 196] (SISO-REF-010 uid 196)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MinefieldSensorTypesRadar {
    #[default]
    Generic = 0,
    GenericGpr = 1,
    GstamidsI = 2,
    GstamidsIi = 3,
    HstamidsI = 4,
    HstamidsIi = 5,
}

impl MinefieldSensorTypesRadar {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Generic),
            1 => Some(Self::GenericGpr),
            2 => Some(Self::GstamidsI),
            3 => Some(Self::GstamidsIi),
            4 => Some(Self::HstamidsI),
            5 => Some(Self::HstamidsIi),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Generic => "Generic",
            Self::GenericGpr => "Generic GPR",
            Self::GstamidsI => "GSTAMIDS I",
            Self::GstamidsIi => "GSTAMIDS II",
            Self::HstamidsI => "HSTAMIDS I",
            Self::HstamidsIi => "HSTAMIDS II",
        }
    }
}


impl Marshal for MinefieldSensorTypesRadar {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for MinefieldSensorTypesRadar {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Generic))
    }
}

impl PduSize for MinefieldSensorTypesRadar {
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
        let original = MinefieldSensorTypesRadar::Generic;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = MinefieldSensorTypesRadar::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = MinefieldSensorTypesRadar::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, MinefieldSensorTypesRadar::Generic);
    }
}
