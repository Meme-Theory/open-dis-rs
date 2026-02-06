use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Transmitter-Antenna Pattern-Reference System [UID 168] (SISO-REF-010 uid 168)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TransmitterAntennaPatternReferenceSystem {
    #[default]
    WorldCoordinates = 1,
    EntityCoordinates = 2,
}

impl TransmitterAntennaPatternReferenceSystem {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::WorldCoordinates),
            2 => Some(Self::EntityCoordinates),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::WorldCoordinates => "World Coordinates",
            Self::EntityCoordinates => "Entity Coordinates",
        }
    }
}


impl Marshal for TransmitterAntennaPatternReferenceSystem {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TransmitterAntennaPatternReferenceSystem {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::WorldCoordinates))
    }
}

impl PduSize for TransmitterAntennaPatternReferenceSystem {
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
        let original = TransmitterAntennaPatternReferenceSystem::WorldCoordinates;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = TransmitterAntennaPatternReferenceSystem::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TransmitterAntennaPatternReferenceSystem::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TransmitterAntennaPatternReferenceSystem::WorldCoordinates);
    }
}
