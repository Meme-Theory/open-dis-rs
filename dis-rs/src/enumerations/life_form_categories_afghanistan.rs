use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form Categories-Afghanistan [UID 501] (SISO-REF-010 uid 501)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormCategoriesAfghanistan {
    #[default]
    AfghanNationalArmy = 11,
    AfghanAirForce = 13,
    NationalDirectorateOfSecurity = 51,
    AfghanNationalPolice = 52,
    AfghanBorderPolice = 53,
    AfghanNationalCivilOrderPolice = 54,
    AfghanPublicProtectionForce = 55,
    NonMilitaryNationalGovernmentAgencies = 70,
    TerroristCombatant = 101,
    HumanitarianOrganizations = 120,
    RedCrescent = 121,
    Civilian = 130,
    Press = 133,
}

impl LifeFormCategoriesAfghanistan {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            11 => Some(Self::AfghanNationalArmy),
            13 => Some(Self::AfghanAirForce),
            51 => Some(Self::NationalDirectorateOfSecurity),
            52 => Some(Self::AfghanNationalPolice),
            53 => Some(Self::AfghanBorderPolice),
            54 => Some(Self::AfghanNationalCivilOrderPolice),
            55 => Some(Self::AfghanPublicProtectionForce),
            70 => Some(Self::NonMilitaryNationalGovernmentAgencies),
            101 => Some(Self::TerroristCombatant),
            120 => Some(Self::HumanitarianOrganizations),
            121 => Some(Self::RedCrescent),
            130 => Some(Self::Civilian),
            133 => Some(Self::Press),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::AfghanNationalArmy => "Afghan National Army (ANA)",
            Self::AfghanAirForce => "Afghan Air Force (AAF)",
            Self::NationalDirectorateOfSecurity => "National Directorate of Security (NDS)",
            Self::AfghanNationalPolice => "Afghan National Police (ANP)",
            Self::AfghanBorderPolice => "Afghan Border Police (ABP)",
            Self::AfghanNationalCivilOrderPolice => "Afghan National Civil Order Police (ANCOP)",
            Self::AfghanPublicProtectionForce => "Afghan Public Protection Force (APPF)",
            Self::NonMilitaryNationalGovernmentAgencies => "Non-Military National Government Agencies",
            Self::TerroristCombatant => "Terrorist Combatant",
            Self::HumanitarianOrganizations => "Humanitarian Organizations",
            Self::RedCrescent => "Red Crescent",
            Self::Civilian => "Civilian",
            Self::Press => "Press",
        }
    }
}


impl Marshal for LifeFormCategoriesAfghanistan {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormCategoriesAfghanistan {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::AfghanNationalArmy))
    }
}

impl PduSize for LifeFormCategoriesAfghanistan {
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
        let original = LifeFormCategoriesAfghanistan::AfghanNationalArmy;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [11]);
        let decoded = LifeFormCategoriesAfghanistan::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormCategoriesAfghanistan::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormCategoriesAfghanistan::AfghanNationalArmy);
    }
}
