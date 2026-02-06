use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Gridded Data Domain [UID 898] (SISO-REF-010 uid 898)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum GriddedDataDomain {
    #[default]
    Other = 0,
    GriddedDataLandCategories = 1,
    GriddedDataAirCategories = 2,
    GriddedDataSurfaceCategories = 3,
    GriddedDataSubsurfaceCategories = 4,
    GriddedDataSpaceCategories = 5,
}

impl GriddedDataDomain {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::GriddedDataLandCategories),
            2 => Some(Self::GriddedDataAirCategories),
            3 => Some(Self::GriddedDataSurfaceCategories),
            4 => Some(Self::GriddedDataSubsurfaceCategories),
            5 => Some(Self::GriddedDataSpaceCategories),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::GriddedDataLandCategories => "Gridded Data - Land Categories",
            Self::GriddedDataAirCategories => "Gridded Data - Air Categories",
            Self::GriddedDataSurfaceCategories => "Gridded Data - Surface Categories",
            Self::GriddedDataSubsurfaceCategories => "Gridded Data - Subsurface Categories",
            Self::GriddedDataSpaceCategories => "Gridded Data - Space Categories",
        }
    }
}


impl Marshal for GriddedDataDomain {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for GriddedDataDomain {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for GriddedDataDomain {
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
        let original = GriddedDataDomain::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = GriddedDataDomain::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = GriddedDataDomain::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, GriddedDataDomain::Other);
    }
}
