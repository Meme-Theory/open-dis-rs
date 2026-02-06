use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Gridded Data-Coordinate System [UID 244] (SISO-REF-010 uid 244)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum GriddedDataCoordinateSystem {
    #[default]
    RightHandedCartesian = 0,
    LeftHandedCartesian = 1,
    LatitudeLongitudeHeight = 2,
    LatitudeLongitudeDepth = 3,
}

impl GriddedDataCoordinateSystem {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::RightHandedCartesian),
            1 => Some(Self::LeftHandedCartesian),
            2 => Some(Self::LatitudeLongitudeHeight),
            3 => Some(Self::LatitudeLongitudeDepth),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::RightHandedCartesian => "Right handed Cartesian (local topographic projection: east, north, up)",
            Self::LeftHandedCartesian => "Left handed Cartesian (local topographic projection: east, north, down)",
            Self::LatitudeLongitudeHeight => "Latitude, Longitude, Height",
            Self::LatitudeLongitudeDepth => "Latitude, Longitude, Depth",
        }
    }
}


impl Marshal for GriddedDataCoordinateSystem {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for GriddedDataCoordinateSystem {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::RightHandedCartesian))
    }
}

impl PduSize for GriddedDataCoordinateSystem {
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
        let original = GriddedDataCoordinateSystem::RightHandedCartesian;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = GriddedDataCoordinateSystem::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = GriddedDataCoordinateSystem::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, GriddedDataCoordinateSystem::RightHandedCartesian);
    }
}
