use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-Object General-Damage [UID 405] (SISO-REF-010 uid 405)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceObjectGeneralDamage {
    #[default]
    NoDamage = 0,
    Damaged = 1,
    Destroyed = 2,
}

impl AppearanceObjectGeneralDamage {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoDamage),
            1 => Some(Self::Damaged),
            2 => Some(Self::Destroyed),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoDamage => "No Damage",
            Self::Damaged => "Damaged",
            Self::Destroyed => "Destroyed",
        }
    }
}


impl Marshal for AppearanceObjectGeneralDamage {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceObjectGeneralDamage {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoDamage))
    }
}

impl PduSize for AppearanceObjectGeneralDamage {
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
        let original = AppearanceObjectGeneralDamage::NoDamage;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceObjectGeneralDamage::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceObjectGeneralDamage::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceObjectGeneralDamage::NoDamage);
    }
}
