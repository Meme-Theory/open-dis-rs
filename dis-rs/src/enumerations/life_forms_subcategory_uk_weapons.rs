use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Forms-Subcategory-U.K. Weapons [UID 18] (SISO-REF-010 uid 18)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormsSubcategoryUKWeapons {
    #[default]
    Law80 = 1,
    Blowpipe = 2,
    Javelin = 3,
    _51MmMortar = 4,
    Slr762MmRifle = 5,
    Sterling9MmSubmachineGun = 6,
    L7a2GeneralPurposeMg = 7,
    L6WombatRecoillessRifle = 8,
    CarlGustav89MmRecoillessRifle = 9,
    Sa80IndividualLightSupportWeapon = 10,
    Trigat = 11,
    MilanAtMissile = 12,
}

impl LifeFormsSubcategoryUKWeapons {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Law80),
            2 => Some(Self::Blowpipe),
            3 => Some(Self::Javelin),
            4 => Some(Self::_51MmMortar),
            5 => Some(Self::Slr762MmRifle),
            6 => Some(Self::Sterling9MmSubmachineGun),
            7 => Some(Self::L7a2GeneralPurposeMg),
            8 => Some(Self::L6WombatRecoillessRifle),
            9 => Some(Self::CarlGustav89MmRecoillessRifle),
            10 => Some(Self::Sa80IndividualLightSupportWeapon),
            11 => Some(Self::Trigat),
            12 => Some(Self::MilanAtMissile),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Law80 => "LAW 80",
            Self::Blowpipe => "Blowpipe",
            Self::Javelin => "Javelin",
            Self::_51MmMortar => "51-mm mortar",
            Self::Slr762MmRifle => "SLR 7.62-mm rifle",
            Self::Sterling9MmSubmachineGun => "Sterling 9-mm submachine gun",
            Self::L7a2GeneralPurposeMg => "L7A2 general purpose MG",
            Self::L6WombatRecoillessRifle => "L6 Wombat Recoilless rifle,",
            Self::CarlGustav89MmRecoillessRifle => "Carl Gustav 89-mm recoilless rifle",
            Self::Sa80IndividualLightSupportWeapon => "SA80 Individual/light support weapon",
            Self::Trigat => "Trigat",
            Self::MilanAtMissile => "Milan AT missile",
        }
    }
}


impl Marshal for LifeFormsSubcategoryUKWeapons {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormsSubcategoryUKWeapons {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Law80))
    }
}

impl PduSize for LifeFormsSubcategoryUKWeapons {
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
        let original = LifeFormsSubcategoryUKWeapons::Law80;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = LifeFormsSubcategoryUKWeapons::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormsSubcategoryUKWeapons::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormsSubcategoryUKWeapons::Law80);
    }
}
