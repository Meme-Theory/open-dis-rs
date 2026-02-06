use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Minefield-Sensor Types-FLIR [UID 195] (SISO-REF-010 uid 195)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MinefieldSensorTypesFlir {
    #[default]
    Generic35 = 0,
    Generic812 = 1,
    AstamidsI = 2,
    AstamidsIi = 3,
    Gstamids35 = 4,
    Gstamids812 = 5,
    Hstamids35 = 6,
    Hstamids812 = 7,
    Cobra35 = 8,
    Cobra812 = 9,
}

impl MinefieldSensorTypesFlir {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Generic35),
            1 => Some(Self::Generic812),
            2 => Some(Self::AstamidsI),
            3 => Some(Self::AstamidsIi),
            4 => Some(Self::Gstamids35),
            5 => Some(Self::Gstamids812),
            6 => Some(Self::Hstamids35),
            7 => Some(Self::Hstamids812),
            8 => Some(Self::Cobra35),
            9 => Some(Self::Cobra812),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Generic35 => "Generic 3-5",
            Self::Generic812 => "Generic 8-12",
            Self::AstamidsI => "ASTAMIDS I",
            Self::AstamidsIi => "ASTAMIDS II",
            Self::Gstamids35 => "GSTAMIDS 3-5",
            Self::Gstamids812 => "GSTAMIDS 8-12",
            Self::Hstamids35 => "HSTAMIDS 3-5",
            Self::Hstamids812 => "HSTAMIDS 8-12",
            Self::Cobra35 => "COBRA 3-5",
            Self::Cobra812 => "COBRA 8-12",
        }
    }
}


impl Marshal for MinefieldSensorTypesFlir {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for MinefieldSensorTypesFlir {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Generic35))
    }
}

impl PduSize for MinefieldSensorTypesFlir {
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
        let original = MinefieldSensorTypesFlir::Generic35;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = MinefieldSensorTypesFlir::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = MinefieldSensorTypesFlir::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, MinefieldSensorTypesFlir::Generic35);
    }
}
