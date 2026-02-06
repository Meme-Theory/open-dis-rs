use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form Land Categories [UID 472] (SISO-REF-010 uid 472)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormLandCategories {
    #[default]
    ConventionalArmedForces = 10,
    Army = 11,
    NavalInfantry = 12,
    AirForce = 13,
    Navy = 14,
    CoastGuard = 15,
    UnitedNations = 16,
    SpecialOperationsForces = 30,
    LawEnforcement = 50,
    NonMilitaryNationalGovernmentAgencies = 70,
    RegionalLocalForces = 90,
    IrregularForces = 100,
    TerroristCombatant = 101,
    Insurgent = 102,
    ParamilitaryForces = 110,
    HumanitarianOrganizations = 120,
    Civilian = 130,
    EmergencyMedicalTechnician = 131,
    Firefighter = 132,
    Press = 133,
    Mammal = 200,
    Reptile = 201,
    Amphibian = 202,
    Insect = 203,
    Arachnid = 204,
    Mollusk = 205,
    Marsupial = 206,
}

impl LifeFormLandCategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            10 => Some(Self::ConventionalArmedForces),
            11 => Some(Self::Army),
            12 => Some(Self::NavalInfantry),
            13 => Some(Self::AirForce),
            14 => Some(Self::Navy),
            15 => Some(Self::CoastGuard),
            16 => Some(Self::UnitedNations),
            30 => Some(Self::SpecialOperationsForces),
            50 => Some(Self::LawEnforcement),
            70 => Some(Self::NonMilitaryNationalGovernmentAgencies),
            90 => Some(Self::RegionalLocalForces),
            100 => Some(Self::IrregularForces),
            101 => Some(Self::TerroristCombatant),
            102 => Some(Self::Insurgent),
            110 => Some(Self::ParamilitaryForces),
            120 => Some(Self::HumanitarianOrganizations),
            130 => Some(Self::Civilian),
            131 => Some(Self::EmergencyMedicalTechnician),
            132 => Some(Self::Firefighter),
            133 => Some(Self::Press),
            200 => Some(Self::Mammal),
            201 => Some(Self::Reptile),
            202 => Some(Self::Amphibian),
            203 => Some(Self::Insect),
            204 => Some(Self::Arachnid),
            205 => Some(Self::Mollusk),
            206 => Some(Self::Marsupial),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::ConventionalArmedForces => "Conventional Armed Forces",
            Self::Army => "Army",
            Self::NavalInfantry => "Naval Infantry (Marines)",
            Self::AirForce => "Air Force",
            Self::Navy => "Navy",
            Self::CoastGuard => "Coast Guard",
            Self::UnitedNations => "United Nations",
            Self::SpecialOperationsForces => "Special Operations Forces (SOF)",
            Self::LawEnforcement => "Law Enforcement",
            Self::NonMilitaryNationalGovernmentAgencies => "Non-Military National Government Agencies",
            Self::RegionalLocalForces => "Regional / Local Forces",
            Self::IrregularForces => "Irregular Forces",
            Self::TerroristCombatant => "Terrorist Combatant",
            Self::Insurgent => "Insurgent",
            Self::ParamilitaryForces => "Paramilitary Forces",
            Self::HumanitarianOrganizations => "Humanitarian Organizations",
            Self::Civilian => "Civilian",
            Self::EmergencyMedicalTechnician => "Emergency Medical Technician (EMT)",
            Self::Firefighter => "Firefighter",
            Self::Press => "Press",
            Self::Mammal => "Mammal",
            Self::Reptile => "Reptile",
            Self::Amphibian => "Amphibian",
            Self::Insect => "Insect",
            Self::Arachnid => "Arachnid",
            Self::Mollusk => "Mollusk",
            Self::Marsupial => "Marsupial",
        }
    }
}


impl Marshal for LifeFormLandCategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormLandCategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::ConventionalArmedForces))
    }
}

impl PduSize for LifeFormLandCategories {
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
        let original = LifeFormLandCategories::ConventionalArmedForces;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [10]);
        let decoded = LifeFormLandCategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormLandCategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormLandCategories::ConventionalArmedForces);
    }
}
