use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// EA Control Modifier [UID 771] (SISO-REF-010 uid 771)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EaControlModifier {
    #[default]
    NoChange = 0,
    SectorJamBoundedRegion = 1,
    SectorJamAngularExtent = 2,
    DirectedJam = 3,
    JamHold = 10,
    JamHoldMusicState = 11,
    JamHoldCeaseState = 12,
    JamHoldConditionalJamming = 13,
    JamHoldCooperativeJamming = 14,
    DecoyControl = 20,
    LocalControl = 99,
}

impl EaControlModifier {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoChange),
            1 => Some(Self::SectorJamBoundedRegion),
            2 => Some(Self::SectorJamAngularExtent),
            3 => Some(Self::DirectedJam),
            10 => Some(Self::JamHold),
            11 => Some(Self::JamHoldMusicState),
            12 => Some(Self::JamHoldCeaseState),
            13 => Some(Self::JamHoldConditionalJamming),
            14 => Some(Self::JamHoldCooperativeJamming),
            20 => Some(Self::DecoyControl),
            99 => Some(Self::LocalControl),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoChange => "No Change",
            Self::SectorJamBoundedRegion => "Sector Jam Bounded Region",
            Self::SectorJamAngularExtent => "Sector Jam Angular Extent",
            Self::DirectedJam => "Directed Jam",
            Self::JamHold => "Jam Hold",
            Self::JamHoldMusicState => "Jam Hold : Music State",
            Self::JamHoldCeaseState => "Jam Hold : Cease State",
            Self::JamHoldConditionalJamming => "Jam Hold : Conditional Jamming",
            Self::JamHoldCooperativeJamming => "Jam Hold : Cooperative Jamming",
            Self::DecoyControl => "Decoy Control",
            Self::LocalControl => "Local Control",
        }
    }
}


impl Marshal for EaControlModifier {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EaControlModifier {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoChange))
    }
}

impl PduSize for EaControlModifier {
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
        let original = EaControlModifier::NoChange;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EaControlModifier::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EaControlModifier::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EaControlModifier::NoChange);
    }
}
