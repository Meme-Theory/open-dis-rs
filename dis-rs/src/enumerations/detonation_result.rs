use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Detonation Result [UID 62] (SISO-REF-010 uid 62)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DetonationResult {
    #[default]
    Other = 0,
    EntityImpact = 1,
    EntityProximateDetonation = 2,
    GroundImpact = 3,
    GroundProximateDetonation = 4,
    Detonation = 5,
    NoneOrNoDetonation = 6,
    HeHitSmall = 7,
    HeHitMedium = 8,
    HeHitLarge = 9,
    ArmorPiercingHit = 10,
    DirtBlastSmall = 11,
    DirtBlastMedium = 12,
    DirtBlastLarge = 13,
    WaterBlastSmall = 14,
    WaterBlastMedium = 15,
    WaterBlastLarge = 16,
    AirHit = 17,
    BuildingHitSmall = 18,
    BuildingHitMedium = 19,
    BuildingHitLarge = 20,
    MineClearingLineCharge = 21,
    EnvironmentObjectImpact = 22,
    EnvironmentObjectProximateDetonation = 23,
    WaterImpact = 24,
    AirBurst = 25,
    KillWithFragmentType1 = 26,
    KillWithFragmentType2 = 27,
    KillWithFragmentType3 = 28,
    KillWithFragmentType1AfterFlyOutFailure = 29,
    KillWithFragmentType2AfterFlyOutFailure = 30,
    MissDueToFlyOutFailure = 31,
    MissDueToEndGameFailure = 32,
    MissDueToFlyOutAndEndGameFailure = 33,
}

impl DetonationResult {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::EntityImpact),
            2 => Some(Self::EntityProximateDetonation),
            3 => Some(Self::GroundImpact),
            4 => Some(Self::GroundProximateDetonation),
            5 => Some(Self::Detonation),
            6 => Some(Self::NoneOrNoDetonation),
            7 => Some(Self::HeHitSmall),
            8 => Some(Self::HeHitMedium),
            9 => Some(Self::HeHitLarge),
            10 => Some(Self::ArmorPiercingHit),
            11 => Some(Self::DirtBlastSmall),
            12 => Some(Self::DirtBlastMedium),
            13 => Some(Self::DirtBlastLarge),
            14 => Some(Self::WaterBlastSmall),
            15 => Some(Self::WaterBlastMedium),
            16 => Some(Self::WaterBlastLarge),
            17 => Some(Self::AirHit),
            18 => Some(Self::BuildingHitSmall),
            19 => Some(Self::BuildingHitMedium),
            20 => Some(Self::BuildingHitLarge),
            21 => Some(Self::MineClearingLineCharge),
            22 => Some(Self::EnvironmentObjectImpact),
            23 => Some(Self::EnvironmentObjectProximateDetonation),
            24 => Some(Self::WaterImpact),
            25 => Some(Self::AirBurst),
            26 => Some(Self::KillWithFragmentType1),
            27 => Some(Self::KillWithFragmentType2),
            28 => Some(Self::KillWithFragmentType3),
            29 => Some(Self::KillWithFragmentType1AfterFlyOutFailure),
            30 => Some(Self::KillWithFragmentType2AfterFlyOutFailure),
            31 => Some(Self::MissDueToFlyOutFailure),
            32 => Some(Self::MissDueToEndGameFailure),
            33 => Some(Self::MissDueToFlyOutAndEndGameFailure),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::EntityImpact => "Entity Impact",
            Self::EntityProximateDetonation => "Entity Proximate Detonation",
            Self::GroundImpact => "Ground Impact",
            Self::GroundProximateDetonation => "Ground Proximate Detonation",
            Self::Detonation => "Detonation",
            Self::NoneOrNoDetonation => "None or No Detonation (Dud)",
            Self::HeHitSmall => "HE hit, small",
            Self::HeHitMedium => "HE hit, medium",
            Self::HeHitLarge => "HE hit, large",
            Self::ArmorPiercingHit => "Armor-piercing hit",
            Self::DirtBlastSmall => "Dirt blast, small",
            Self::DirtBlastMedium => "Dirt blast, medium",
            Self::DirtBlastLarge => "Dirt blast, large",
            Self::WaterBlastSmall => "Water blast, small",
            Self::WaterBlastMedium => "Water blast, medium",
            Self::WaterBlastLarge => "Water blast, large",
            Self::AirHit => "Air hit",
            Self::BuildingHitSmall => "Building hit, small",
            Self::BuildingHitMedium => "Building hit, medium",
            Self::BuildingHitLarge => "Building hit, large",
            Self::MineClearingLineCharge => "Mine-clearing line charge",
            Self::EnvironmentObjectImpact => "Environment object impact",
            Self::EnvironmentObjectProximateDetonation => "Environment object proximate detonation",
            Self::WaterImpact => "Water Impact",
            Self::AirBurst => "Air Burst",
            Self::KillWithFragmentType1 => "Kill with fragment type 1",
            Self::KillWithFragmentType2 => "Kill with fragment type 2",
            Self::KillWithFragmentType3 => "Kill with fragment type 3",
            Self::KillWithFragmentType1AfterFlyOutFailure => "Kill with fragment type 1 after fly-out failure",
            Self::KillWithFragmentType2AfterFlyOutFailure => "Kill with fragment type 2 after fly-out failure",
            Self::MissDueToFlyOutFailure => "Miss due to fly-out failure",
            Self::MissDueToEndGameFailure => "Miss due to end-game failure",
            Self::MissDueToFlyOutAndEndGameFailure => "Miss due to fly-out and end-game failure",
        }
    }
}


impl Marshal for DetonationResult {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for DetonationResult {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for DetonationResult {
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
        let original = DetonationResult::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = DetonationResult::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = DetonationResult::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, DetonationResult::Other);
    }
}
