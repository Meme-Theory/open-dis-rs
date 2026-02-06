use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-Life Form Weapon/Implement [UID 393] (SISO-REF-010 uid 393)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceLifeFormWeaponImplement {
    #[default]
    NotPresent = 0,
    Stowed = 1,
    DeployedActive = 2,
    FiringPositionInUse = 3,
}

impl AppearanceLifeFormWeaponImplement {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotPresent),
            1 => Some(Self::Stowed),
            2 => Some(Self::DeployedActive),
            3 => Some(Self::FiringPositionInUse),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotPresent => "Not Present",
            Self::Stowed => "Stowed",
            Self::DeployedActive => "Deployed/Active",
            Self::FiringPositionInUse => "Firing Position/In Use",
        }
    }
}


impl Marshal for AppearanceLifeFormWeaponImplement {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceLifeFormWeaponImplement {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotPresent))
    }
}

impl PduSize for AppearanceLifeFormWeaponImplement {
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
        let original = AppearanceLifeFormWeaponImplement::NotPresent;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceLifeFormWeaponImplement::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceLifeFormWeaponImplement::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceLifeFormWeaponImplement::NotPresent);
    }
}
