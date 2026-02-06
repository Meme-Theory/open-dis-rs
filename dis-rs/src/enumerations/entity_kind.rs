use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Entity Kind [UID 7] (SISO-REF-010 uid 7)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EntityKind {
    #[default]
    Other = 0,
    Platform = 1,
    Munition = 2,
    LifeForm = 3,
    Environmental = 4,
    CulturalFeature = 5,
    Supply = 6,
    Radio = 7,
    Expendable = 8,
    SensorEmitter = 9,
    CommandAndControl = 10,
}

impl EntityKind {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Platform),
            2 => Some(Self::Munition),
            3 => Some(Self::LifeForm),
            4 => Some(Self::Environmental),
            5 => Some(Self::CulturalFeature),
            6 => Some(Self::Supply),
            7 => Some(Self::Radio),
            8 => Some(Self::Expendable),
            9 => Some(Self::SensorEmitter),
            10 => Some(Self::CommandAndControl),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Platform => "Platform",
            Self::Munition => "Munition",
            Self::LifeForm => "Life form",
            Self::Environmental => "Environmental",
            Self::CulturalFeature => "Cultural feature",
            Self::Supply => "Supply",
            Self::Radio => "Radio",
            Self::Expendable => "Expendable",
            Self::SensorEmitter => "Sensor/Emitter",
            Self::CommandAndControl => "Command and Control (C2) Logical Object",
        }
    }
}


impl Marshal for EntityKind {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EntityKind {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for EntityKind {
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
        let original = EntityKind::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EntityKind::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EntityKind::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EntityKind::Other);
    }
}
