use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Aggregate State-Subcategory [UID 208] (SISO-REF-010 uid 208)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AggregateStateSubcategory {
    #[default]
    Other = 0,
    CavalryTroop = 1,
    Armor = 2,
    Infantry = 3,
    MechanizedInfantry = 4,
    Cavalry = 5,
    ArmoredCavalry = 6,
    Artillery = 7,
    SelfPropelledArtillery = 8,
    CloseAirSupport = 9,
    Engineer = 10,
    AirDefenseArtillery = 11,
    AntiTank = 12,
    ArmyAviationFixedWing = 13,
    ArmyAviationRotaryWing = 14,
    ArmyAttackHelicopter = 15,
    AirCavalry = 16,
    ArmorHeavyTaskForce = 17,
    MotorizedRifle = 18,
    MechanizedHeavyTaskForce = 19,
    CommandPost = 20,
    Cewi = 21,
    TankOnly = 22,
}

impl AggregateStateSubcategory {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::CavalryTroop),
            2 => Some(Self::Armor),
            3 => Some(Self::Infantry),
            4 => Some(Self::MechanizedInfantry),
            5 => Some(Self::Cavalry),
            6 => Some(Self::ArmoredCavalry),
            7 => Some(Self::Artillery),
            8 => Some(Self::SelfPropelledArtillery),
            9 => Some(Self::CloseAirSupport),
            10 => Some(Self::Engineer),
            11 => Some(Self::AirDefenseArtillery),
            12 => Some(Self::AntiTank),
            13 => Some(Self::ArmyAviationFixedWing),
            14 => Some(Self::ArmyAviationRotaryWing),
            15 => Some(Self::ArmyAttackHelicopter),
            16 => Some(Self::AirCavalry),
            17 => Some(Self::ArmorHeavyTaskForce),
            18 => Some(Self::MotorizedRifle),
            19 => Some(Self::MechanizedHeavyTaskForce),
            20 => Some(Self::CommandPost),
            21 => Some(Self::Cewi),
            22 => Some(Self::TankOnly),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::CavalryTroop => "Cavalry Troop",
            Self::Armor => "Armor",
            Self::Infantry => "Infantry",
            Self::MechanizedInfantry => "Mechanized Infantry",
            Self::Cavalry => "Cavalry",
            Self::ArmoredCavalry => "Armored Cavalry",
            Self::Artillery => "Artillery",
            Self::SelfPropelledArtillery => "Self-Propelled Artillery",
            Self::CloseAirSupport => "Close Air Support",
            Self::Engineer => "Engineer",
            Self::AirDefenseArtillery => "Air Defense Artillery",
            Self::AntiTank => "Anti-Tank",
            Self::ArmyAviationFixedWing => "Army Aviation Fixed-wing",
            Self::ArmyAviationRotaryWing => "Army Aviation Rotary-wing",
            Self::ArmyAttackHelicopter => "Army Attack Helicopter",
            Self::AirCavalry => "Air Cavalry",
            Self::ArmorHeavyTaskForce => "Armor Heavy Task Force",
            Self::MotorizedRifle => "Motorized Rifle",
            Self::MechanizedHeavyTaskForce => "Mechanized Heavy Task Force",
            Self::CommandPost => "Command Post",
            Self::Cewi => "CEWI",
            Self::TankOnly => "Tank only",
        }
    }
}


impl Marshal for AggregateStateSubcategory {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AggregateStateSubcategory {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for AggregateStateSubcategory {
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
        let original = AggregateStateSubcategory::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AggregateStateSubcategory::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AggregateStateSubcategory::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AggregateStateSubcategory::Other);
    }
}
