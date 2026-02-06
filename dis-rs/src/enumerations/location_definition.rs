use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Location Definition [UID 46] (SISO-REF-010 uid 46)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LocationDefinition {
    #[default]
    PointLocation = 0,
    LinearObjectLocation = 1,
    ArealObjectLocation = 2,
}

impl LocationDefinition {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::PointLocation),
            1 => Some(Self::LinearObjectLocation),
            2 => Some(Self::ArealObjectLocation),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::PointLocation => "Point Location (Center of Bounding Volume)",
            Self::LinearObjectLocation => "Linear Object Location (start point of first Segment)",
            Self::ArealObjectLocation => "Areal Object Location (center of centroid or bounding volume)",
        }
    }
}


impl Marshal for LocationDefinition {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LocationDefinition {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::PointLocation))
    }
}

impl PduSize for LocationDefinition {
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
        let original = LocationDefinition::PointLocation;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LocationDefinition::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LocationDefinition::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LocationDefinition::PointLocation);
    }
}
