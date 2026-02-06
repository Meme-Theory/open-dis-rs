use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Expendable-Surface Category [UID 26] (SISO-REF-010 uid 26)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ExpendableSurfaceCategory {
    #[default]
    Other = 0,
    Flare = 2,
    ActiveEmitter = 4,
    PassiveDecoy = 5,
    SmokeGenerator = 8,
    NoiseMakerDecoy = 9,
    CombinedFlareAndSmokeGenerator = 12,
    SarBuoy = 14,
}

impl ExpendableSurfaceCategory {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            2 => Some(Self::Flare),
            4 => Some(Self::ActiveEmitter),
            5 => Some(Self::PassiveDecoy),
            8 => Some(Self::SmokeGenerator),
            9 => Some(Self::NoiseMakerDecoy),
            12 => Some(Self::CombinedFlareAndSmokeGenerator),
            14 => Some(Self::SarBuoy),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Flare => "Flare",
            Self::ActiveEmitter => "Active Emitter",
            Self::PassiveDecoy => "Passive Decoy",
            Self::SmokeGenerator => "Smoke Generator",
            Self::NoiseMakerDecoy => "Noise-Maker Decoy",
            Self::CombinedFlareAndSmokeGenerator => "Combined Flare and Smoke Generator",
            Self::SarBuoy => "SAR Buoy",
        }
    }
}


impl Marshal for ExpendableSurfaceCategory {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ExpendableSurfaceCategory {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for ExpendableSurfaceCategory {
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
        let original = ExpendableSurfaceCategory::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ExpendableSurfaceCategory::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ExpendableSurfaceCategory::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ExpendableSurfaceCategory::Other);
    }
}
