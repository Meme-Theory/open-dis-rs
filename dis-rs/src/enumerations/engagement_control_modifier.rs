use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Engagement Control Modifier [UID 770] (SISO-REF-010 uid 770)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EngagementControlModifier {
    #[default]
    NoChange = 0,
    SectorProtectBoundedRegion = 1,
    SectorProtectAngularExtent = 2,
    DirectedEngage = 3,
    WeaponsHold = 10,
    WeaponsHoldFreeStatus = 11,
    WeaponsHoldTightStatus = 12,
    WeaponsHoldConditionalEngagement = 13,
    WeaponsHoldCooperativeEngagement = 14,
    LocalControl = 99,
}

impl EngagementControlModifier {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoChange),
            1 => Some(Self::SectorProtectBoundedRegion),
            2 => Some(Self::SectorProtectAngularExtent),
            3 => Some(Self::DirectedEngage),
            10 => Some(Self::WeaponsHold),
            11 => Some(Self::WeaponsHoldFreeStatus),
            12 => Some(Self::WeaponsHoldTightStatus),
            13 => Some(Self::WeaponsHoldConditionalEngagement),
            14 => Some(Self::WeaponsHoldCooperativeEngagement),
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
            Self::SectorProtectBoundedRegion => "Sector Protect Bounded Region",
            Self::SectorProtectAngularExtent => "Sector Protect Angular Extent",
            Self::DirectedEngage => "Directed Engage",
            Self::WeaponsHold => "Weapons Hold",
            Self::WeaponsHoldFreeStatus => "Weapons Hold : Free Status",
            Self::WeaponsHoldTightStatus => "Weapons Hold : Tight Status",
            Self::WeaponsHoldConditionalEngagement => "Weapons Hold : Conditional Engagement",
            Self::WeaponsHoldCooperativeEngagement => "Weapons Hold : Cooperative Engagement",
            Self::LocalControl => "Local Control",
        }
    }
}


impl Marshal for EngagementControlModifier {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EngagementControlModifier {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoChange))
    }
}

impl PduSize for EngagementControlModifier {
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
        let original = EngagementControlModifier::NoChange;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EngagementControlModifier::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EngagementControlModifier::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EngagementControlModifier::NoChange);
    }
}
