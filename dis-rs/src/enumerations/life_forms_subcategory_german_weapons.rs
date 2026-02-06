use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Forms-Subcategory-German Weapons [UID 20] (SISO-REF-010 uid 20)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormsSubcategoryGermanWeapons {
    #[default]
    G3Rifle = 1,
    G11Rifle = 2,
    P1Pistol = 3,
    Mg3MachineGun = 4,
    MilanMissile = 5,
    Mp1UziSubmachineGun = 6,
    Panzerfaust3LightAntiTankWeapon = 7,
    Dm19HandGrenade = 8,
    Dm29HandGrenade = 9,
}

impl LifeFormsSubcategoryGermanWeapons {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::G3Rifle),
            2 => Some(Self::G11Rifle),
            3 => Some(Self::P1Pistol),
            4 => Some(Self::Mg3MachineGun),
            5 => Some(Self::MilanMissile),
            6 => Some(Self::Mp1UziSubmachineGun),
            7 => Some(Self::Panzerfaust3LightAntiTankWeapon),
            8 => Some(Self::Dm19HandGrenade),
            9 => Some(Self::Dm29HandGrenade),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::G3Rifle => "G3 rifle",
            Self::G11Rifle => "G11 rifle",
            Self::P1Pistol => "P1 pistol",
            Self::Mg3MachineGun => "MG3 machine gun",
            Self::MilanMissile => "Milan missile",
            Self::Mp1UziSubmachineGun => "MP1 Uzi submachine gun",
            Self::Panzerfaust3LightAntiTankWeapon => "Panzerfaust 3 Light Anti-Tank Weapon",
            Self::Dm19HandGrenade => "DM19 hand grenade",
            Self::Dm29HandGrenade => "DM29 hand grenade",
        }
    }
}


impl Marshal for LifeFormsSubcategoryGermanWeapons {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormsSubcategoryGermanWeapons {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::G3Rifle))
    }
}

impl PduSize for LifeFormsSubcategoryGermanWeapons {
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
        let original = LifeFormsSubcategoryGermanWeapons::G3Rifle;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = LifeFormsSubcategoryGermanWeapons::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormsSubcategoryGermanWeapons::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormsSubcategoryGermanWeapons::G3Rifle);
    }
}
