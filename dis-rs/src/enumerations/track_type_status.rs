use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Track Type Status [UID 775] (SISO-REF-010 uid 775)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TrackTypeStatus {
    #[default]
    NoStatement = 0,
    SmallAircraft = 1,
    MediumAircraft = 2,
    LargeAircraft = 3,
    CruiseMissile = 4,
    BallisticMissile = 5,
    GlideBomb = 6,
    BallisticBomb = 7,
    HypersonicMissile = 8,
}

impl TrackTypeStatus {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::SmallAircraft),
            2 => Some(Self::MediumAircraft),
            3 => Some(Self::LargeAircraft),
            4 => Some(Self::CruiseMissile),
            5 => Some(Self::BallisticMissile),
            6 => Some(Self::GlideBomb),
            7 => Some(Self::BallisticBomb),
            8 => Some(Self::HypersonicMissile),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::SmallAircraft => "Small Aircraft",
            Self::MediumAircraft => "Medium Aircraft",
            Self::LargeAircraft => "Large Aircraft",
            Self::CruiseMissile => "Cruise Missile",
            Self::BallisticMissile => "Ballistic Missile",
            Self::GlideBomb => "Glide Bomb",
            Self::BallisticBomb => "Ballistic Bomb",
            Self::HypersonicMissile => "Hypersonic Missile",
        }
    }
}


impl Marshal for TrackTypeStatus {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TrackTypeStatus {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for TrackTypeStatus {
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
        let original = TrackTypeStatus::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TrackTypeStatus::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TrackTypeStatus::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TrackTypeStatus::NoStatement);
    }
}
