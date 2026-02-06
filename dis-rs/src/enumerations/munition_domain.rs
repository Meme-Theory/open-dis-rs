use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Munition Domain [UID 14] (SISO-REF-010 uid 14)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MunitionDomain {
    #[default]
    Other = 0,
    AntiAir = 1,
    AntiArmor = 2,
    AntiGuidedWeapon = 3,
    AntiRadar = 4,
    AntiSatellite = 5,
    AntiShip = 6,
    AntiSubmarine = 7,
    AntiPersonnel = 8,
    BattlefieldSupport = 9,
    Strategic = 10,
    Tactical = 11,
    DirectedEnergy = 12,
}

impl MunitionDomain {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::AntiAir),
            2 => Some(Self::AntiArmor),
            3 => Some(Self::AntiGuidedWeapon),
            4 => Some(Self::AntiRadar),
            5 => Some(Self::AntiSatellite),
            6 => Some(Self::AntiShip),
            7 => Some(Self::AntiSubmarine),
            8 => Some(Self::AntiPersonnel),
            9 => Some(Self::BattlefieldSupport),
            10 => Some(Self::Strategic),
            11 => Some(Self::Tactical),
            12 => Some(Self::DirectedEnergy),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::AntiAir => "Anti-Air",
            Self::AntiArmor => "Anti-Armor",
            Self::AntiGuidedWeapon => "Anti-Guided Weapon",
            Self::AntiRadar => "Anti-Radar",
            Self::AntiSatellite => "Anti-Satellite",
            Self::AntiShip => "Anti-Ship",
            Self::AntiSubmarine => "Anti-Submarine",
            Self::AntiPersonnel => "Anti-Personnel",
            Self::BattlefieldSupport => "Battlefield Support",
            Self::Strategic => "Strategic",
            Self::Tactical => "Tactical",
            Self::DirectedEnergy => "Directed Energy (DE) Weapon",
        }
    }
}


impl Marshal for MunitionDomain {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for MunitionDomain {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for MunitionDomain {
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
        let original = MunitionDomain::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = MunitionDomain::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = MunitionDomain::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, MunitionDomain::Other);
    }
}
