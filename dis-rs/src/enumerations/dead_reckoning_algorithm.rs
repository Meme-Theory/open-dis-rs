use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Dead Reckoning Algorithm [UID 44] (SISO-REF-010 uid 44)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DeadReckoningAlgorithm {
    #[default]
    Other = 0,
    StaticNonMovingEntity = 1,
    Drm = 2,
    Drm2 = 3,
    Drm3 = 4,
    Drm4 = 5,
    Drm5 = 6,
    Drm6 = 7,
    Drm7 = 8,
    Drm8 = 9,
    CombinedParabolicCircular = 10,
}

impl DeadReckoningAlgorithm {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::StaticNonMovingEntity),
            2 => Some(Self::Drm),
            3 => Some(Self::Drm2),
            4 => Some(Self::Drm3),
            5 => Some(Self::Drm4),
            6 => Some(Self::Drm5),
            7 => Some(Self::Drm6),
            8 => Some(Self::Drm7),
            9 => Some(Self::Drm8),
            10 => Some(Self::CombinedParabolicCircular),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::StaticNonMovingEntity => "Static - Non-moving Entity",
            Self::Drm => "DRM (FPW) - Constant Velocity / Low Acceleration Linear Motion Entity",
            Self::Drm2 => "DRM (RPW) - Constant Velocity / Low Acceleration Linear Motion Entity with Extrapolation of Orientation",
            Self::Drm3 => "DRM (RVW) - High Speed or Maneuvering Entity with Extrapolation of Orientation",
            Self::Drm4 => "DRM (FVW) - High Speed or Maneuvering Entity",
            Self::Drm5 => "DRM (FPB) - Similar to FPW except in Body Coordinates",
            Self::Drm6 => "DRM (RPB) - Similar to RPW except in Body Coordinates",
            Self::Drm7 => "DRM (RVB) - Similar to RVW except in Body Coordinates",
            Self::Drm8 => "DRM (FVB) - Similar to FVW except in Body Coordinates",
            Self::CombinedParabolicCircular => "Combined Parabolic/Circular (CPC)",
        }
    }
}


impl Marshal for DeadReckoningAlgorithm {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for DeadReckoningAlgorithm {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for DeadReckoningAlgorithm {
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
        let original = DeadReckoningAlgorithm::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = DeadReckoningAlgorithm::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = DeadReckoningAlgorithm::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, DeadReckoningAlgorithm::Other);
    }
}
