use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Weather and Gridded Data Land Categories [UID 47] (SISO-REF-010 uid 47)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum WeatherAndGriddedDataLandCategories {
    #[default]
    NotUsed = 0,
    Soil = 1,
    Trench = 2,
    TerrainSurface = 3,
}

impl WeatherAndGriddedDataLandCategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotUsed),
            1 => Some(Self::Soil),
            2 => Some(Self::Trench),
            3 => Some(Self::TerrainSurface),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotUsed => "Not Used",
            Self::Soil => "Soil",
            Self::Trench => "Trench",
            Self::TerrainSurface => "Terrain Surface",
        }
    }
}


impl Marshal for WeatherAndGriddedDataLandCategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for WeatherAndGriddedDataLandCategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotUsed))
    }
}

impl PduSize for WeatherAndGriddedDataLandCategories {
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
        let original = WeatherAndGriddedDataLandCategories::NotUsed;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = WeatherAndGriddedDataLandCategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = WeatherAndGriddedDataLandCategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, WeatherAndGriddedDataLandCategories::NotUsed);
    }
}
