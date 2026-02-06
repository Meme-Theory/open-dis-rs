use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Object Kind [UID 225] (SISO-REF-010 uid 225)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ObjectKind {
    #[default]
    Other = 0,
    Obstacle = 1,
    PreparedPosition = 2,
    CulturalFeature = 3,
    Passageway = 4,
    TacticalSmoke = 5,
    ObstacleMarker = 6,
    ObstacleBreach = 7,
    EnvironmentalObject = 8,
}

impl ObjectKind {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Obstacle),
            2 => Some(Self::PreparedPosition),
            3 => Some(Self::CulturalFeature),
            4 => Some(Self::Passageway),
            5 => Some(Self::TacticalSmoke),
            6 => Some(Self::ObstacleMarker),
            7 => Some(Self::ObstacleBreach),
            8 => Some(Self::EnvironmentalObject),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Obstacle => "Obstacle",
            Self::PreparedPosition => "Prepared Position",
            Self::CulturalFeature => "Cultural Feature",
            Self::Passageway => "Passageway",
            Self::TacticalSmoke => "Tactical Smoke",
            Self::ObstacleMarker => "Obstacle Marker",
            Self::ObstacleBreach => "Obstacle Breach",
            Self::EnvironmentalObject => "Environmental Object",
        }
    }
}


impl Marshal for ObjectKind {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ObjectKind {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for ObjectKind {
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
        let original = ObjectKind::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ObjectKind::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ObjectKind::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ObjectKind::Other);
    }
}
