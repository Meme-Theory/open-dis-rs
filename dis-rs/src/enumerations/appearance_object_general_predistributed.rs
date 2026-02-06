use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-Object General-Predistributed [UID 406] (SISO-REF-010 uid 406)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceObjectGeneralPredistributed {
    #[default]
    ObjectCreatedDuringTheExercise = 0,
    ObjectPredistributedPriorToExerciseStart = 1,
}

impl AppearanceObjectGeneralPredistributed {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::ObjectCreatedDuringTheExercise),
            1 => Some(Self::ObjectPredistributedPriorToExerciseStart),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::ObjectCreatedDuringTheExercise => "Object Created During the Exercise",
            Self::ObjectPredistributedPriorToExerciseStart => "Object Predistributed Prior to Exercise Start",
        }
    }
}


impl Marshal for AppearanceObjectGeneralPredistributed {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceObjectGeneralPredistributed {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::ObjectCreatedDuringTheExercise))
    }
}

impl PduSize for AppearanceObjectGeneralPredistributed {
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
        let original = AppearanceObjectGeneralPredistributed::ObjectCreatedDuringTheExercise;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceObjectGeneralPredistributed::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceObjectGeneralPredistributed::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceObjectGeneralPredistributed::ObjectCreatedDuringTheExercise);
    }
}
