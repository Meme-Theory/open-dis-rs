use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-Life Form Compliance Status [UID 391] (SISO-REF-010 uid 391)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceLifeFormComplianceStatus {
    #[default]
    NotSpecified = 0,
    Detained = 1,
    Surrender = 2,
    UsingFists = 3,
    VerbalAbuseLevel1 = 4,
    VerbalAbuseLevel2 = 5,
    VerbalAbuseLevel3 = 6,
    PassiveResistanceLevel1 = 7,
    PassiveResistanceLevel2 = 8,
    PassiveResistanceLevel3 = 9,
    UsingNonLethalWeapon1 = 10,
    UsingNonLethalWeapon2 = 11,
    UsingNonLethalWeapon3 = 12,
    UsingNonLethalWeapon4 = 13,
    UsingNonLethalWeapon5 = 14,
    UsingNonLethalWeapon6 = 15,
}

impl AppearanceLifeFormComplianceStatus {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotSpecified),
            1 => Some(Self::Detained),
            2 => Some(Self::Surrender),
            3 => Some(Self::UsingFists),
            4 => Some(Self::VerbalAbuseLevel1),
            5 => Some(Self::VerbalAbuseLevel2),
            6 => Some(Self::VerbalAbuseLevel3),
            7 => Some(Self::PassiveResistanceLevel1),
            8 => Some(Self::PassiveResistanceLevel2),
            9 => Some(Self::PassiveResistanceLevel3),
            10 => Some(Self::UsingNonLethalWeapon1),
            11 => Some(Self::UsingNonLethalWeapon2),
            12 => Some(Self::UsingNonLethalWeapon3),
            13 => Some(Self::UsingNonLethalWeapon4),
            14 => Some(Self::UsingNonLethalWeapon5),
            15 => Some(Self::UsingNonLethalWeapon6),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotSpecified => "Not Specified",
            Self::Detained => "Detained",
            Self::Surrender => "Surrender",
            Self::UsingFists => "Using Fists",
            Self::VerbalAbuseLevel1 => "Verbal Abuse Level 1",
            Self::VerbalAbuseLevel2 => "Verbal Abuse Level 2",
            Self::VerbalAbuseLevel3 => "Verbal Abuse Level 3",
            Self::PassiveResistanceLevel1 => "Passive Resistance Level 1",
            Self::PassiveResistanceLevel2 => "Passive Resistance Level 2",
            Self::PassiveResistanceLevel3 => "Passive Resistance Level 3",
            Self::UsingNonLethalWeapon1 => "Using Non-Lethal Weapon 1",
            Self::UsingNonLethalWeapon2 => "Using Non-Lethal Weapon 2",
            Self::UsingNonLethalWeapon3 => "Using Non-Lethal Weapon 3",
            Self::UsingNonLethalWeapon4 => "Using Non-Lethal Weapon 4",
            Self::UsingNonLethalWeapon5 => "Using Non-Lethal Weapon 5",
            Self::UsingNonLethalWeapon6 => "Using Non-Lethal Weapon 6",
        }
    }
}


impl Marshal for AppearanceLifeFormComplianceStatus {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceLifeFormComplianceStatus {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotSpecified))
    }
}

impl PduSize for AppearanceLifeFormComplianceStatus {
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
        let original = AppearanceLifeFormComplianceStatus::NotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceLifeFormComplianceStatus::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceLifeFormComplianceStatus::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceLifeFormComplianceStatus::NotSpecified);
    }
}
