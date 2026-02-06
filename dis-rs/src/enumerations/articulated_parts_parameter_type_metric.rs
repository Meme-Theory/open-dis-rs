use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Articulated Parts-Parameter Type Metric [UID 886] (SISO-REF-010 uid 886)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ArticulatedPartsParameterTypeMetric {
    #[default]
    NotSpecified = 0,
    Position = 1,
    Extension = 2,
    X = 3,
    Y = 4,
    Z = 5,
    Azimuth = 6,
    Elevation = 7,
    Rotation = 8,
}

impl ArticulatedPartsParameterTypeMetric {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotSpecified),
            1 => Some(Self::Position),
            2 => Some(Self::Extension),
            3 => Some(Self::X),
            4 => Some(Self::Y),
            5 => Some(Self::Z),
            6 => Some(Self::Azimuth),
            7 => Some(Self::Elevation),
            8 => Some(Self::Rotation),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotSpecified => "Not Specified",
            Self::Position => "Position",
            Self::Extension => "Extension",
            Self::X => "X",
            Self::Y => "Y",
            Self::Z => "Z",
            Self::Azimuth => "Azimuth",
            Self::Elevation => "Elevation",
            Self::Rotation => "Rotation",
        }
    }
}


impl Marshal for ArticulatedPartsParameterTypeMetric {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ArticulatedPartsParameterTypeMetric {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotSpecified))
    }
}

impl PduSize for ArticulatedPartsParameterTypeMetric {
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
        let original = ArticulatedPartsParameterTypeMetric::NotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ArticulatedPartsParameterTypeMetric::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ArticulatedPartsParameterTypeMetric::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ArticulatedPartsParameterTypeMetric::NotSpecified);
    }
}
