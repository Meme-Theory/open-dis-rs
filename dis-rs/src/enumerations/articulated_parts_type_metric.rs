use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Articulated Parts-Type Metric [UID 58] (SISO-REF-010 uid 58)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ArticulatedPartsTypeMetric {
    #[default]
    NotSpecified = 0,
    Position = 1,
    PositionRate = 2,
    Extension = 3,
    ExtensionRate = 4,
    X = 5,
    XRate = 6,
    Y = 7,
    YRate = 8,
    Z = 9,
    ZRate = 10,
    Azimuth = 11,
    AzimuthRate = 12,
    Elevation = 13,
    ElevationRate = 14,
    Rotation = 15,
    RotationRate = 16,
}

impl ArticulatedPartsTypeMetric {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotSpecified),
            1 => Some(Self::Position),
            2 => Some(Self::PositionRate),
            3 => Some(Self::Extension),
            4 => Some(Self::ExtensionRate),
            5 => Some(Self::X),
            6 => Some(Self::XRate),
            7 => Some(Self::Y),
            8 => Some(Self::YRate),
            9 => Some(Self::Z),
            10 => Some(Self::ZRate),
            11 => Some(Self::Azimuth),
            12 => Some(Self::AzimuthRate),
            13 => Some(Self::Elevation),
            14 => Some(Self::ElevationRate),
            15 => Some(Self::Rotation),
            16 => Some(Self::RotationRate),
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
            Self::PositionRate => "Position Rate",
            Self::Extension => "Extension",
            Self::ExtensionRate => "Extension Rate",
            Self::X => "X",
            Self::XRate => "X Rate",
            Self::Y => "Y",
            Self::YRate => "Y Rate",
            Self::Z => "Z",
            Self::ZRate => "Z Rate",
            Self::Azimuth => "Azimuth",
            Self::AzimuthRate => "Azimuth Rate",
            Self::Elevation => "Elevation",
            Self::ElevationRate => "Elevation Rate",
            Self::Rotation => "Rotation",
            Self::RotationRate => "Rotation Rate",
        }
    }
}


impl Marshal for ArticulatedPartsTypeMetric {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ArticulatedPartsTypeMetric {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotSpecified))
    }
}

impl PduSize for ArticulatedPartsTypeMetric {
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
        let original = ArticulatedPartsTypeMetric::NotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ArticulatedPartsTypeMetric::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ArticulatedPartsTypeMetric::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ArticulatedPartsTypeMetric::NotSpecified);
    }
}
