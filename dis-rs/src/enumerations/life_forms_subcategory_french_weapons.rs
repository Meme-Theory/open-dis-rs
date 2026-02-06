use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Forms-Subcategory-French Weapons [UID 19] (SISO-REF-010 uid 19)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormsSubcategoryFrenchWeapons {
    #[default]
    AclStrim = 1,
    MistralMissile = 2,
    MilanAtMissile = 3,
    LracF189MmAtRocketLauncher = 4,
    FaMasRifle = 5,
    Aa52MachineGun = 6,
    _58MmRifleGrenade = 7,
    FrF1SniperRifle = 8,
}

impl LifeFormsSubcategoryFrenchWeapons {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::AclStrim),
            2 => Some(Self::MistralMissile),
            3 => Some(Self::MilanAtMissile),
            4 => Some(Self::LracF189MmAtRocketLauncher),
            5 => Some(Self::FaMasRifle),
            6 => Some(Self::Aa52MachineGun),
            7 => Some(Self::_58MmRifleGrenade),
            8 => Some(Self::FrF1SniperRifle),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::AclStrim => "ACL-STRIM",
            Self::MistralMissile => "Mistral missile",
            Self::MilanAtMissile => "Milan AT missile",
            Self::LracF189MmAtRocketLauncher => "LRAC F1 89-mm AT rocket launcher",
            Self::FaMasRifle => "FA-MAS rifle",
            Self::Aa52MachineGun => "AA-52 machine gun",
            Self::_58MmRifleGrenade => "58-mm rifle grenade",
            Self::FrF1SniperRifle => "FR-F1 sniper rifle",
        }
    }
}


impl Marshal for LifeFormsSubcategoryFrenchWeapons {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormsSubcategoryFrenchWeapons {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::AclStrim))
    }
}

impl PduSize for LifeFormsSubcategoryFrenchWeapons {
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
        let original = LifeFormsSubcategoryFrenchWeapons::AclStrim;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = LifeFormsSubcategoryFrenchWeapons::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormsSubcategoryFrenchWeapons::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormsSubcategoryFrenchWeapons::AclStrim);
    }
}
