use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// DE Fire-Pulse Shape [UID 312] (SISO-REF-010 uid 312)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DeFirePulseShape {
    #[default]
    Other = 0,
    SquareWave = 1,
    ContinuousWave = 2,
    Gaussian = 3,
}

impl DeFirePulseShape {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::SquareWave),
            2 => Some(Self::ContinuousWave),
            3 => Some(Self::Gaussian),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::SquareWave => "Square Wave",
            Self::ContinuousWave => "Continuous Wave",
            Self::Gaussian => "Gaussian",
        }
    }
}


impl Marshal for DeFirePulseShape {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for DeFirePulseShape {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for DeFirePulseShape {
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
        let original = DeFirePulseShape::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = DeFirePulseShape::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = DeFirePulseShape::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, DeFirePulseShape::Other);
    }
}
