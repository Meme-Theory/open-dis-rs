use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Weapon Non-specific [UID 514] (SISO-REF-010 uid 514)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificWeaponNonSpecific {
    #[default]
    Other = 0,
    Knife = 10,
    HandGrenade = 20,
    SmokeGrenade = 21,
    MortarRound = 22,
    Machete = 50,
    ExplosiveVest = 100,
    M18a1Claymore = 150,
    MineClearingLineCharge = 160,
}

impl LifeFormHumanSpecificWeaponNonSpecific {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            10 => Some(Self::Knife),
            20 => Some(Self::HandGrenade),
            21 => Some(Self::SmokeGrenade),
            22 => Some(Self::MortarRound),
            50 => Some(Self::Machete),
            100 => Some(Self::ExplosiveVest),
            150 => Some(Self::M18a1Claymore),
            160 => Some(Self::MineClearingLineCharge),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Knife => "Knife",
            Self::HandGrenade => "Hand Grenade",
            Self::SmokeGrenade => "Smoke Grenade",
            Self::MortarRound => "Mortar Round",
            Self::Machete => "Machete",
            Self::ExplosiveVest => "Explosive Vest",
            Self::M18a1Claymore => "M18A1 Claymore",
            Self::MineClearingLineCharge => "Mine Clearing Line Charge",
        }
    }
}


impl Marshal for LifeFormHumanSpecificWeaponNonSpecific {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificWeaponNonSpecific {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificWeaponNonSpecific {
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
        let original = LifeFormHumanSpecificWeaponNonSpecific::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificWeaponNonSpecific::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificWeaponNonSpecific::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificWeaponNonSpecific::Other);
    }
}
