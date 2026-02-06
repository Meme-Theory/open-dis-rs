use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Expendable-Subsurface Category [UID 27] (SISO-REF-010 uid 27)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ExpendableSubsurfaceCategory {
    #[default]
    Other = 0,
    ActiveEmitter = 4,
    PassiveDecoy = 5,
    Signal = 7,
    NoiseMakerDecoy = 9,
    BubbleMakerDecoy = 10,
    MultiModeDecoy = 11,
}

impl ExpendableSubsurfaceCategory {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            4 => Some(Self::ActiveEmitter),
            5 => Some(Self::PassiveDecoy),
            7 => Some(Self::Signal),
            9 => Some(Self::NoiseMakerDecoy),
            10 => Some(Self::BubbleMakerDecoy),
            11 => Some(Self::MultiModeDecoy),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::ActiveEmitter => "Active emitter",
            Self::PassiveDecoy => "Passive decoy",
            Self::Signal => "Signal",
            Self::NoiseMakerDecoy => "Noise-Maker Decoy",
            Self::BubbleMakerDecoy => "Bubble-Maker Decoy",
            Self::MultiModeDecoy => "Multi-Mode Decoy",
        }
    }
}


impl Marshal for ExpendableSubsurfaceCategory {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ExpendableSubsurfaceCategory {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for ExpendableSubsurfaceCategory {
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
        let original = ExpendableSubsurfaceCategory::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ExpendableSubsurfaceCategory::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ExpendableSubsurfaceCategory::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ExpendableSubsurfaceCategory::Other);
    }
}
