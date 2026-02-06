use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Specific Dimension Enumerations for Air Area Size [UID 132] (SISO-REF-010 uid 132)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SpecificDimensionEnumerationsForAirAreaSize {
    #[default]
    SmallFlockSwarm = 222,
    SmallFlockSwarmDense = 223,
    MediumFlockSwarm = 224,
    MediumFlockSwarmDense = 225,
    LargeFlockSwarm = 226,
    LargeFlockSwarmDense = 227,
}

impl SpecificDimensionEnumerationsForAirAreaSize {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            222 => Some(Self::SmallFlockSwarm),
            223 => Some(Self::SmallFlockSwarmDense),
            224 => Some(Self::MediumFlockSwarm),
            225 => Some(Self::MediumFlockSwarmDense),
            226 => Some(Self::LargeFlockSwarm),
            227 => Some(Self::LargeFlockSwarmDense),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SmallFlockSwarm => "Small Flock/Swarm (.5km long x 5m wide - 1km x 5m)",
            Self::SmallFlockSwarmDense => "Small Flock/Swarm, Dense (.5km long x 5m wide - 1km x 5m)",
            Self::MediumFlockSwarm => "Medium Flock/Swarm (1km long x 10m wide - 2km x 10m)",
            Self::MediumFlockSwarmDense => "Medium Flock/Swarm, Dense (1km long x 10m wide - 2km x 10m)",
            Self::LargeFlockSwarm => "Large Flock/Swarm (10km long x 100m wide - 20km x 100m)",
            Self::LargeFlockSwarmDense => "Large Flock/Swarm, Dense (10km long x 100m wide - 20km x 100m)",
        }
    }
}


impl Marshal for SpecificDimensionEnumerationsForAirAreaSize {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SpecificDimensionEnumerationsForAirAreaSize {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::SmallFlockSwarm))
    }
}

impl PduSize for SpecificDimensionEnumerationsForAirAreaSize {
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
        let original = SpecificDimensionEnumerationsForAirAreaSize::SmallFlockSwarm;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [222]);
        let decoded = SpecificDimensionEnumerationsForAirAreaSize::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SpecificDimensionEnumerationsForAirAreaSize::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SpecificDimensionEnumerationsForAirAreaSize::SmallFlockSwarm);
    }
}
