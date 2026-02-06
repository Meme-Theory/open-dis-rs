use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Jamming Technique - Intent [UID 720] (SISO-REF-010 uid 720)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum JammingTechniqueIntent {
    #[default]
    IntentNotSpecified = 0,
    Range = 10,
    Velocity = 20,
    Angle = 30,
    MultipleFalseTargets = 40,
}

impl JammingTechniqueIntent {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::IntentNotSpecified),
            10 => Some(Self::Range),
            20 => Some(Self::Velocity),
            30 => Some(Self::Angle),
            40 => Some(Self::MultipleFalseTargets),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::IntentNotSpecified => "Intent Not Specified",
            Self::Range => "Range",
            Self::Velocity => "Velocity",
            Self::Angle => "Angle",
            Self::MultipleFalseTargets => "Multiple False Targets",
        }
    }
}


impl Marshal for JammingTechniqueIntent {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for JammingTechniqueIntent {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::IntentNotSpecified))
    }
}

impl PduSize for JammingTechniqueIntent {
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
        let original = JammingTechniqueIntent::IntentNotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = JammingTechniqueIntent::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = JammingTechniqueIntent::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, JammingTechniqueIntent::IntentNotSpecified);
    }
}
