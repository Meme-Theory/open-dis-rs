use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Weapon Engagement Status [UID 773] (SISO-REF-010 uid 773)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum WeaponEngagementStatus {
    #[default]
    NoStatement = 0,
    Track = 1,
    Engaging = 2,
    WeaponInFlight = 3,
    PartiallyDamaged = 4,
    Destroyed = 5,
    Disengaging = 6,
}

impl WeaponEngagementStatus {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Track),
            2 => Some(Self::Engaging),
            3 => Some(Self::WeaponInFlight),
            4 => Some(Self::PartiallyDamaged),
            5 => Some(Self::Destroyed),
            6 => Some(Self::Disengaging),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::Track => "Track",
            Self::Engaging => "Engaging",
            Self::WeaponInFlight => "Weapon in Flight",
            Self::PartiallyDamaged => "Partially Damaged",
            Self::Destroyed => "Destroyed",
            Self::Disengaging => "Disengaging",
        }
    }
}


impl Marshal for WeaponEngagementStatus {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for WeaponEngagementStatus {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for WeaponEngagementStatus {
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
        let original = WeaponEngagementStatus::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = WeaponEngagementStatus::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = WeaponEngagementStatus::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, WeaponEngagementStatus::NoStatement);
    }
}
