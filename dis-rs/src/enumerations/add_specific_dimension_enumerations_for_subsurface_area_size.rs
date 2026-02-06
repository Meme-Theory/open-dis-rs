use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Add Specific Dimension Enumerations for Subsurface Area Size [UID 133] (SISO-REF-010 uid 133)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AddSpecificDimensionEnumerationsForSubsurfaceAreaSize {
    #[default]
    SmallSchool = 222,
    SmallSchoolDense = 223,
    MediumSchool = 224,
    MediumSchoolDense = 225,
    LargeSchool = 226,
    LargeSchoolDense = 227,
}

impl AddSpecificDimensionEnumerationsForSubsurfaceAreaSize {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            222 => Some(Self::SmallSchool),
            223 => Some(Self::SmallSchoolDense),
            224 => Some(Self::MediumSchool),
            225 => Some(Self::MediumSchoolDense),
            226 => Some(Self::LargeSchool),
            227 => Some(Self::LargeSchoolDense),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SmallSchool => "Small School (.5km long x 250m wide x 83m deep - 1km x .5km x 166m)",
            Self::SmallSchoolDense => "Small School, Dense (.5km long x 250m wide x 83m deep - 1km x .5km x 166m)",
            Self::MediumSchool => "Medium School (.5km x 1km x 125m - 1km x 2km x 500m)",
            Self::MediumSchoolDense => "Medium School, Dense (.5km x 1km x 125m - 1km x 2km x 500m)",
            Self::LargeSchool => "Large School (5km x 2km x 500m - 10km x 4km x 1km)",
            Self::LargeSchoolDense => "Large School, Dense (5km x 2km x 500m - 10km x 4km x 1km)",
        }
    }
}


impl Marshal for AddSpecificDimensionEnumerationsForSubsurfaceAreaSize {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AddSpecificDimensionEnumerationsForSubsurfaceAreaSize {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::SmallSchool))
    }
}

impl PduSize for AddSpecificDimensionEnumerationsForSubsurfaceAreaSize {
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
        let original = AddSpecificDimensionEnumerationsForSubsurfaceAreaSize::SmallSchool;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [222]);
        let decoded = AddSpecificDimensionEnumerationsForSubsurfaceAreaSize::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AddSpecificDimensionEnumerationsForSubsurfaceAreaSize::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AddSpecificDimensionEnumerationsForSubsurfaceAreaSize::SmallSchool);
    }
}
