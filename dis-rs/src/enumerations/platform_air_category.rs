use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Air Category [UID 10] (SISO-REF-010 uid 10)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformAirCategory {
    #[default]
    Other = 0,
    FighterAirDefense = 1,
    AttackStrike = 2,
    Bomber = 3,
    CargoTanker = 4,
    AswPatrolObservation = 5,
    ElectronicWarfare = 6,
    Reconnaissance = 7,
    SurveillanceC2 = 8,
    AirSeaRescue = 9,
    AttackHelicopter = 20,
    UtilityHelicopter = 21,
    AntiSubmarineWarfarePatrolHelicopter = 22,
    CargoHelicopter = 23,
    ObservationHelicopter = 24,
    SpecialOperationsHelicopter = 25,
    TrainingHelicopter = 26,
    Trainer = 40,
    Unmanned = 50,
    NonCombatantCommercialAircraft = 57,
    CivilianUltralightAircraftNonRigidWing = 80,
    CivilianUltralightAircraftRigidWing = 81,
    CivilianFixedWingAircraftGlider = 83,
    CivilianFixedWingAircraftLightSport = 84,
    CivilianFixedWingAircraftSmall = 85,
    CivilianFixedWingAircraftMedium = 86,
    CivilianFixedWingAircraftLarge = 87,
    CivilianFixedWingAircraftHeavy = 88,
    CivilianHelicopterSmall = 90,
    CivilianHelicopterMedium = 91,
    CivilianHelicopterLarge = 92,
    CivilianAutogyro = 93,
    CivilianLighterThanAirBalloon = 100,
    CivilianLighterThanAirAirship = 101,
}

impl PlatformAirCategory {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::FighterAirDefense),
            2 => Some(Self::AttackStrike),
            3 => Some(Self::Bomber),
            4 => Some(Self::CargoTanker),
            5 => Some(Self::AswPatrolObservation),
            6 => Some(Self::ElectronicWarfare),
            7 => Some(Self::Reconnaissance),
            8 => Some(Self::SurveillanceC2),
            9 => Some(Self::AirSeaRescue),
            20 => Some(Self::AttackHelicopter),
            21 => Some(Self::UtilityHelicopter),
            22 => Some(Self::AntiSubmarineWarfarePatrolHelicopter),
            23 => Some(Self::CargoHelicopter),
            24 => Some(Self::ObservationHelicopter),
            25 => Some(Self::SpecialOperationsHelicopter),
            26 => Some(Self::TrainingHelicopter),
            40 => Some(Self::Trainer),
            50 => Some(Self::Unmanned),
            57 => Some(Self::NonCombatantCommercialAircraft),
            80 => Some(Self::CivilianUltralightAircraftNonRigidWing),
            81 => Some(Self::CivilianUltralightAircraftRigidWing),
            83 => Some(Self::CivilianFixedWingAircraftGlider),
            84 => Some(Self::CivilianFixedWingAircraftLightSport),
            85 => Some(Self::CivilianFixedWingAircraftSmall),
            86 => Some(Self::CivilianFixedWingAircraftMedium),
            87 => Some(Self::CivilianFixedWingAircraftLarge),
            88 => Some(Self::CivilianFixedWingAircraftHeavy),
            90 => Some(Self::CivilianHelicopterSmall),
            91 => Some(Self::CivilianHelicopterMedium),
            92 => Some(Self::CivilianHelicopterLarge),
            93 => Some(Self::CivilianAutogyro),
            100 => Some(Self::CivilianLighterThanAirBalloon),
            101 => Some(Self::CivilianLighterThanAirAirship),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::FighterAirDefense => "Fighter/Air Defense",
            Self::AttackStrike => "Attack/Strike",
            Self::Bomber => "Bomber",
            Self::CargoTanker => "Cargo/Tanker",
            Self::AswPatrolObservation => "ASW/Patrol/Observation",
            Self::ElectronicWarfare => "Electronic Warfare (EW)",
            Self::Reconnaissance => "Reconnaissance",
            Self::SurveillanceC2 => "Surveillance/C2 (Airborne Early Warning)",
            Self::AirSeaRescue => "Air-Sea Rescue (ASR)",
            Self::AttackHelicopter => "Attack Helicopter",
            Self::UtilityHelicopter => "Utility Helicopter",
            Self::AntiSubmarineWarfarePatrolHelicopter => "Anti-Submarine Warfare/Patrol Helicopter",
            Self::CargoHelicopter => "Cargo Helicopter",
            Self::ObservationHelicopter => "Observation Helicopter",
            Self::SpecialOperationsHelicopter => "Special Operations Helicopter",
            Self::TrainingHelicopter => "Training Helicopter",
            Self::Trainer => "Trainer",
            Self::Unmanned => "Unmanned",
            Self::NonCombatantCommercialAircraft => "Non-Combatant Commercial Aircraft",
            Self::CivilianUltralightAircraftNonRigidWing => "Civilian Ultralight Aircraft, Non-rigid Wing",
            Self::CivilianUltralightAircraftRigidWing => "Civilian Ultralight Aircraft, Rigid Wing",
            Self::CivilianFixedWingAircraftGlider => "Civilian Fixed Wing Aircraft, Glider",
            Self::CivilianFixedWingAircraftLightSport => "Civilian Fixed Wing Aircraft, Light Sport (up to 1320 lbs / 600 kg)",
            Self::CivilianFixedWingAircraftSmall => "Civilian Fixed Wing Aircraft, Small (up to 12,500 lbs / 5,670 kg)",
            Self::CivilianFixedWingAircraftMedium => "Civilian Fixed Wing Aircraft, Medium (up to 41,000 lbs / 18,597 kg)",
            Self::CivilianFixedWingAircraftLarge => "Civilian Fixed Wing Aircraft, Large (up to 255,000 lbs / 115,666 kg)",
            Self::CivilianFixedWingAircraftHeavy => "Civilian Fixed Wing Aircraft, Heavy (above 255,000 lbs / 115,666 kg)",
            Self::CivilianHelicopterSmall => "Civilian Helicopter, Small (up to 7,000 lbs / 3,175 kg)",
            Self::CivilianHelicopterMedium => "Civilian Helicopter, Medium (up to 20,000 lbs / 9,072 kg)",
            Self::CivilianHelicopterLarge => "Civilian Helicopter, Large (above 20,000 lbs / 9,072 kg)",
            Self::CivilianAutogyro => "Civilian Autogyro",
            Self::CivilianLighterThanAirBalloon => "Civilian Lighter than Air, Balloon",
            Self::CivilianLighterThanAirAirship => "Civilian Lighter than Air, Airship",
        }
    }
}


impl Marshal for PlatformAirCategory {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformAirCategory {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformAirCategory {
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
        let original = PlatformAirCategory::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformAirCategory::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformAirCategory::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformAirCategory::Other);
    }
}
