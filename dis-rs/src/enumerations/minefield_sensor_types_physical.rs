use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Minefield-Sensor Types-Physical [UID 200] (SISO-REF-010 uid 200)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MinefieldSensorTypesPhysical {
    #[default]
    GenericProbe = 0,
    ProbeMetalContent = 1,
    ProbeNoMetalContent = 2,
}

impl MinefieldSensorTypesPhysical {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::GenericProbe),
            1 => Some(Self::ProbeMetalContent),
            2 => Some(Self::ProbeNoMetalContent),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::GenericProbe => "Generic Probe",
            Self::ProbeMetalContent => "Probe, metal content",
            Self::ProbeNoMetalContent => "Probe, no metal content",
        }
    }
}


impl Marshal for MinefieldSensorTypesPhysical {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for MinefieldSensorTypesPhysical {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::GenericProbe))
    }
}

impl PduSize for MinefieldSensorTypesPhysical {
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
        let original = MinefieldSensorTypesPhysical::GenericProbe;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = MinefieldSensorTypesPhysical::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = MinefieldSensorTypesPhysical::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, MinefieldSensorTypesPhysical::GenericProbe);
    }
}
