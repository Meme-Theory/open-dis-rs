use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Grenade Launching Machine Gun [UID 517] (SISO-REF-010 uid 517)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificGrenadeLaunchingMachineGun {
    #[default]
    Other = 0,
    _40x53mmHkGmg = 20,
    _40x53mmMk47Striker = 25,
    _40mmM75 = 26,
    _40mmM129 = 27,
    _40x46mmXm174 = 28,
    _40x46mmMk18Mod0 = 29,
    _40x53mmMk19 = 30,
    _40x46mmMk20Mod0 = 31,
    _30x29mmRag30Sag30 = 40,
    _30x29mmAgs17Plamya = 41,
    _30x29mmAgs30Atlant = 42,
    _40mmVogAgs40Balkan = 43,
    _40x53mmSbLag40 = 44,
    _40x53mmVektorY3 = 50,
    _40x53mmCis40 = 55,
    _40x56mmHowaType96 = 60,
    _40x53mmDaewooPrecisionIndustriesK4 = 65,
    _25x59mmXm307AdvancedCrewServedWeapon = 70,
    _35x32mmQlz87 = 80,
}

impl LifeFormHumanSpecificGrenadeLaunchingMachineGun {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            20 => Some(Self::_40x53mmHkGmg),
            25 => Some(Self::_40x53mmMk47Striker),
            26 => Some(Self::_40mmM75),
            27 => Some(Self::_40mmM129),
            28 => Some(Self::_40x46mmXm174),
            29 => Some(Self::_40x46mmMk18Mod0),
            30 => Some(Self::_40x53mmMk19),
            31 => Some(Self::_40x46mmMk20Mod0),
            40 => Some(Self::_30x29mmRag30Sag30),
            41 => Some(Self::_30x29mmAgs17Plamya),
            42 => Some(Self::_30x29mmAgs30Atlant),
            43 => Some(Self::_40mmVogAgs40Balkan),
            44 => Some(Self::_40x53mmSbLag40),
            50 => Some(Self::_40x53mmVektorY3),
            55 => Some(Self::_40x53mmCis40),
            60 => Some(Self::_40x56mmHowaType96),
            65 => Some(Self::_40x53mmDaewooPrecisionIndustriesK4),
            70 => Some(Self::_25x59mmXm307AdvancedCrewServedWeapon),
            80 => Some(Self::_35x32mmQlz87),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::_40x53mmHkGmg => "40x53mm HK GMG",
            Self::_40x53mmMk47Striker => "40x53mm Mk47 Striker",
            Self::_40mmM75 => "40mm M75",
            Self::_40mmM129 => "40mm M129",
            Self::_40x46mmXm174 => "40x46mm XM 174",
            Self::_40x46mmMk18Mod0 => "40x46mm Mk18 Mod 0",
            Self::_40x53mmMk19 => "40x53mm Mk19",
            Self::_40x46mmMk20Mod0 => "40x46mm Mk20 Mod 0",
            Self::_30x29mmRag30Sag30 => "30x29mm RAG-30/SAG-30",
            Self::_30x29mmAgs17Plamya => "30x29mm AGS-17 Plamya",
            Self::_30x29mmAgs30Atlant => "30x29mm AGS-30 Atlant",
            Self::_40mmVogAgs40Balkan => "40mm VOG AGS-40 Balkan",
            Self::_40x53mmSbLag40 => "40x53mm SB LAG 40",
            Self::_40x53mmVektorY3 => "40x53mm Vektor Y3",
            Self::_40x53mmCis40 => "40x53mm CIS 40",
            Self::_40x56mmHowaType96 => "40x56mm Howa Type-96",
            Self::_40x53mmDaewooPrecisionIndustriesK4 => "40x53mm Daewoo Precision Industries K4",
            Self::_25x59mmXm307AdvancedCrewServedWeapon => "25x59mm XM307 Advanced Crew Served Weapon",
            Self::_35x32mmQlz87 => "35x32mm QLZ87",
        }
    }
}


impl Marshal for LifeFormHumanSpecificGrenadeLaunchingMachineGun {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificGrenadeLaunchingMachineGun {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificGrenadeLaunchingMachineGun {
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
        let original = LifeFormHumanSpecificGrenadeLaunchingMachineGun::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificGrenadeLaunchingMachineGun::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificGrenadeLaunchingMachineGun::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificGrenadeLaunchingMachineGun::Other);
    }
}
