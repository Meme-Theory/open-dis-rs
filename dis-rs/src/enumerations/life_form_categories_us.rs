use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form Categories-U.S. [UID 476] (SISO-REF-010 uid 476)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormCategoriesUS {
    #[default]
    USArmy = 11,
    USMarineCorps = 12,
    USAirForce = 13,
    USNavy = 14,
    USCoastGuard = 15,
    SpecialForces = 30,
    Rangers = 31,
    Arsof = 32,
    ForceReconnaissance = 33,
    NavySeal = 34,
    Afsof = 35,
    DeltaForce = 36,
    FederalBureauOfInvestigation = 51,
    CentralIntelligenceAgency = 52,
    DepartmentOfHomelandSecurity = 53,
    BureauOfAlcoholTobaccoFirearmsAndExplosives = 54,
    USSecretService = 55,
    USMarshal = 56,
    LawEnforcement = 70,
    StatePolice = 71,
    CountySheriffPolice = 72,
    MunicipalPolice = 73,
    RedCross = 124,
}

impl LifeFormCategoriesUS {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            11 => Some(Self::USArmy),
            12 => Some(Self::USMarineCorps),
            13 => Some(Self::USAirForce),
            14 => Some(Self::USNavy),
            15 => Some(Self::USCoastGuard),
            30 => Some(Self::SpecialForces),
            31 => Some(Self::Rangers),
            32 => Some(Self::Arsof),
            33 => Some(Self::ForceReconnaissance),
            34 => Some(Self::NavySeal),
            35 => Some(Self::Afsof),
            36 => Some(Self::DeltaForce),
            51 => Some(Self::FederalBureauOfInvestigation),
            52 => Some(Self::CentralIntelligenceAgency),
            53 => Some(Self::DepartmentOfHomelandSecurity),
            54 => Some(Self::BureauOfAlcoholTobaccoFirearmsAndExplosives),
            55 => Some(Self::USSecretService),
            56 => Some(Self::USMarshal),
            70 => Some(Self::LawEnforcement),
            71 => Some(Self::StatePolice),
            72 => Some(Self::CountySheriffPolice),
            73 => Some(Self::MunicipalPolice),
            124 => Some(Self::RedCross),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::USArmy => "U.S. Army (USA)",
            Self::USMarineCorps => "U.S. Marine Corps (USMC)",
            Self::USAirForce => "U.S. Air Force (USAF)",
            Self::USNavy => "U.S. Navy (USN)",
            Self::USCoastGuard => "U.S. Coast Guard (USCG)",
            Self::SpecialForces => "Special Forces",
            Self::Rangers => "Rangers",
            Self::Arsof => "ARSOF",
            Self::ForceReconnaissance => "Force Reconnaissance",
            Self::NavySeal => "Navy SEAL",
            Self::Afsof => "AFSOF",
            Self::DeltaForce => "Delta Force",
            Self::FederalBureauOfInvestigation => "Federal Bureau of Investigation (FBI)",
            Self::CentralIntelligenceAgency => "Central Intelligence Agency (CIA)",
            Self::DepartmentOfHomelandSecurity => "Department of Homeland Security (DHS)",
            Self::BureauOfAlcoholTobaccoFirearmsAndExplosives => "Bureau of Alcohol, Tobacco, Firearms and Explosives (ATF)",
            Self::USSecretService => "U.S. Secret Service (USSS)",
            Self::USMarshal => "U.S. Marshal",
            Self::LawEnforcement => "Law Enforcement (Non-military)",
            Self::StatePolice => "State Police (Highway Patrol)",
            Self::CountySheriffPolice => "County Sheriff/Police",
            Self::MunicipalPolice => "Municipal Police",
            Self::RedCross => "Red Cross",
        }
    }
}


impl Marshal for LifeFormCategoriesUS {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormCategoriesUS {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::USArmy))
    }
}

impl PduSize for LifeFormCategoriesUS {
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
        let original = LifeFormCategoriesUS::USArmy;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [11]);
        let decoded = LifeFormCategoriesUS::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormCategoriesUS::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormCategoriesUS::USArmy);
    }
}
