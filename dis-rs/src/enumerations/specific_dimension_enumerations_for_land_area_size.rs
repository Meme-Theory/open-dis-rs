use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Specific Dimension Enumerations for Land Area Size [UID 131] (SISO-REF-010 uid 131)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SpecificDimensionEnumerationsForLandAreaSize {
    #[default]
    SmallArea = 222,
    SmallAreaDense = 223,
    MediumArea = 224,
    MediumAreaDense = 225,
    LargeArea = 226,
    LargeAreaDense = 227,
}

impl SpecificDimensionEnumerationsForLandAreaSize {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            222 => Some(Self::SmallArea),
            223 => Some(Self::SmallAreaDense),
            224 => Some(Self::MediumArea),
            225 => Some(Self::MediumAreaDense),
            226 => Some(Self::LargeArea),
            227 => Some(Self::LargeAreaDense),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SmallArea => "Small Area (2,000m2 - 4,000m2 / .5 to 1 sq. acre )",
            Self::SmallAreaDense => "Small Area, Dense (2,000m2 - 4,000m2 / .5 to1 sq. acre)",
            Self::MediumArea => "Medium Area (20,000m2 - 41,000m2 / 10 to 20 sq. acres)",
            Self::MediumAreaDense => "Medium Area, Dense (20,000m2 - 41,000m2 / 10 to 20 sq. acres)",
            Self::LargeArea => "Large Area (40,000m2 - 81,000m2 / 20 to 40 sq. acres)",
            Self::LargeAreaDense => "Large Area, Dense (40,000m2 - 81,000m2 / 20 to 40 sq. acres)",
        }
    }
}


impl Marshal for SpecificDimensionEnumerationsForLandAreaSize {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SpecificDimensionEnumerationsForLandAreaSize {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::SmallArea))
    }
}

impl PduSize for SpecificDimensionEnumerationsForLandAreaSize {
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
        let original = SpecificDimensionEnumerationsForLandAreaSize::SmallArea;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [222]);
        let decoded = SpecificDimensionEnumerationsForLandAreaSize::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SpecificDimensionEnumerationsForLandAreaSize::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SpecificDimensionEnumerationsForLandAreaSize::SmallArea);
    }
}
