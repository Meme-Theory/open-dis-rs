use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Collision Type [UID 189] (SISO-REF-010 uid 189)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CollisionType {
    #[default]
    Inelastic = 0,
    Elastic = 1,
    TheBoomNozzleIsInPhysicalContactWithTheReceptacleAndTheBooms = 2,
    TheBoomTrainersSignalSystemHasSentADisconnectSignalThat = 3,
    DisconnectWithoutASignalBeingSent = 4,
    TheBoomNozzleIsInPhysicalContactWithTheReceptacleAndTheBooms2 = 5,
    BoomSimulatorHasCalculatedThatTheReceiversLatchesHaveBeen = 6,
    ArReceptacleDoorNum1Damaged = 7,
    ArReceptacleDoorNum2Damaged = 8,
    PilotsCockpitWindshieldDamaged = 9,
    CopilotsCockpitWindshieldDamaged = 10,
    PilotsLeftSideWindowDamaged = 11,
    CopilotsRightSideWindowDamaged = 12,
    PilotsEyebrowWindowDamaged = 13,
    CopilotsEyebrowWindowDamaged = 14,
    MlsGlideSlopeNum1AntennaDamaged = 15,
    MlsGlideSlopeNum2AntennaDamaged = 16,
    IlsGlideNum1SlopeAntennaDamaged = 17,
    IlsGlideNum2SlopeAntennaDamaged = 18,
    SkeOmniAntennaDamaged = 19,
    SkeDirectionalAntennaDamaged = 20,
    WeatherRadarAntennaDamaged = 21,
    ComNum1Arc210AntennaDamaged = 22,
    TacanAntennaDamaged = 23,
    MlsAntennaDamaged = 24,
    AfSatcomAntennaDamaged = 25,
    AeroISatcomAntennaDamaged = 26,
    AeroHSatcomAntennaDamaged = 28,
    UhfSatcomAntennaDamaged = 29,
    HmsaAntennaDamaged = 30,
    IffAntennaDamaged = 31,
    LeftSideLandingTaxiLightDamaged = 32,
    RightSideLandingTaxiLightDamaged = 33,
    LeftSideRunwayTurnoffLightDamaged = 34,
    RightSideRunwayTurnoffLightDamaged = 35,
    LeftSideFormationLightDamaged = 36,
    RightSideFormationLightDamaged = 37,
    LeftSideNacelleScanningLightDamaged = 38,
    RightSideNacelleScanningLightDamaged = 39,
    CopilotPitotStaticProbeNum1Damaged = 40,
    CopilotPitotStaticProbeNum2Damaged = 41,
    PilotPitotStaticProbeNum1Damaged = 42,
    PilotPitotStaticProbeNum2Damaged = 43,
    TotalAirTemperatureProbeNum1Damaged = 44,
    TotalAirTemperatureProbeNum2Damaged = 45,
    AngleOfAttackSensorNum1Damaged = 46,
    AngleOfAttackSensorNum2Damaged = 47,
    AngleOfAttackSensorNum3Damaged = 48,
    AngleOfAttackSensorNum4Damaged = 49,
    AngleOfAttackSensorNum5Damaged = 50,
    AngleOfAttackSensorNum6Damaged = 51,
    LeftSideSpoilerDamaged = 52,
    RightSideSpoilerDamaged = 53,
    UpperTcasAntenna = 54,
    BoomNozzleHasClearedTheReceiversRefuelingReceptacle = 55,
}

impl CollisionType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Inelastic),
            1 => Some(Self::Elastic),
            2 => Some(Self::TheBoomNozzleIsInPhysicalContactWithTheReceptacleAndTheBooms),
            3 => Some(Self::TheBoomTrainersSignalSystemHasSentADisconnectSignalThat),
            4 => Some(Self::DisconnectWithoutASignalBeingSent),
            5 => Some(Self::TheBoomNozzleIsInPhysicalContactWithTheReceptacleAndTheBooms2),
            6 => Some(Self::BoomSimulatorHasCalculatedThatTheReceiversLatchesHaveBeen),
            7 => Some(Self::ArReceptacleDoorNum1Damaged),
            8 => Some(Self::ArReceptacleDoorNum2Damaged),
            9 => Some(Self::PilotsCockpitWindshieldDamaged),
            10 => Some(Self::CopilotsCockpitWindshieldDamaged),
            11 => Some(Self::PilotsLeftSideWindowDamaged),
            12 => Some(Self::CopilotsRightSideWindowDamaged),
            13 => Some(Self::PilotsEyebrowWindowDamaged),
            14 => Some(Self::CopilotsEyebrowWindowDamaged),
            15 => Some(Self::MlsGlideSlopeNum1AntennaDamaged),
            16 => Some(Self::MlsGlideSlopeNum2AntennaDamaged),
            17 => Some(Self::IlsGlideNum1SlopeAntennaDamaged),
            18 => Some(Self::IlsGlideNum2SlopeAntennaDamaged),
            19 => Some(Self::SkeOmniAntennaDamaged),
            20 => Some(Self::SkeDirectionalAntennaDamaged),
            21 => Some(Self::WeatherRadarAntennaDamaged),
            22 => Some(Self::ComNum1Arc210AntennaDamaged),
            23 => Some(Self::TacanAntennaDamaged),
            24 => Some(Self::MlsAntennaDamaged),
            25 => Some(Self::AfSatcomAntennaDamaged),
            26 => Some(Self::AeroISatcomAntennaDamaged),
            28 => Some(Self::AeroHSatcomAntennaDamaged),
            29 => Some(Self::UhfSatcomAntennaDamaged),
            30 => Some(Self::HmsaAntennaDamaged),
            31 => Some(Self::IffAntennaDamaged),
            32 => Some(Self::LeftSideLandingTaxiLightDamaged),
            33 => Some(Self::RightSideLandingTaxiLightDamaged),
            34 => Some(Self::LeftSideRunwayTurnoffLightDamaged),
            35 => Some(Self::RightSideRunwayTurnoffLightDamaged),
            36 => Some(Self::LeftSideFormationLightDamaged),
            37 => Some(Self::RightSideFormationLightDamaged),
            38 => Some(Self::LeftSideNacelleScanningLightDamaged),
            39 => Some(Self::RightSideNacelleScanningLightDamaged),
            40 => Some(Self::CopilotPitotStaticProbeNum1Damaged),
            41 => Some(Self::CopilotPitotStaticProbeNum2Damaged),
            42 => Some(Self::PilotPitotStaticProbeNum1Damaged),
            43 => Some(Self::PilotPitotStaticProbeNum2Damaged),
            44 => Some(Self::TotalAirTemperatureProbeNum1Damaged),
            45 => Some(Self::TotalAirTemperatureProbeNum2Damaged),
            46 => Some(Self::AngleOfAttackSensorNum1Damaged),
            47 => Some(Self::AngleOfAttackSensorNum2Damaged),
            48 => Some(Self::AngleOfAttackSensorNum3Damaged),
            49 => Some(Self::AngleOfAttackSensorNum4Damaged),
            50 => Some(Self::AngleOfAttackSensorNum5Damaged),
            51 => Some(Self::AngleOfAttackSensorNum6Damaged),
            52 => Some(Self::LeftSideSpoilerDamaged),
            53 => Some(Self::RightSideSpoilerDamaged),
            54 => Some(Self::UpperTcasAntenna),
            55 => Some(Self::BoomNozzleHasClearedTheReceiversRefuelingReceptacle),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Inelastic => "Inelastic",
            Self::Elastic => "Elastic",
            Self::TheBoomNozzleIsInPhysicalContactWithTheReceptacleAndTheBooms => "The boom nozzle is in physical contact with the receptacle and the booms signal system is operative.",
            Self::TheBoomTrainersSignalSystemHasSentADisconnectSignalThat => "The boom trainers signal system has sent a disconnect signal that should cause the receivers refueling receptacle to unlatch (unless there is a malfunction).",
            Self::DisconnectWithoutASignalBeingSent => "Disconnect without a signal being sent - disconnected by physical means (brute force disconnect, controlled tension disconnect).",
            Self::TheBoomNozzleIsInPhysicalContactWithTheReceptacleAndTheBooms2 => "The boom nozzle is in physical contact with the receptacle and the booms signal system is inoperative.",
            Self::BoomSimulatorHasCalculatedThatTheReceiversLatchesHaveBeen => "Boom simulator has calculated that the receivers latches have been damaged.",
            Self::ArReceptacleDoorNum1Damaged => "AR receptacle door #1 damaged.",
            Self::ArReceptacleDoorNum2Damaged => "AR receptacle door #2 damaged.",
            Self::PilotsCockpitWindshieldDamaged => "Pilots Cockpit Windshield damaged",
            Self::CopilotsCockpitWindshieldDamaged => "Copilots Cockpit Windshield damaged",
            Self::PilotsLeftSideWindowDamaged => "Pilots Left Side Window damaged",
            Self::CopilotsRightSideWindowDamaged => "Copilots Right Side Window damaged",
            Self::PilotsEyebrowWindowDamaged => "Pilots Eyebrow Window damaged",
            Self::CopilotsEyebrowWindowDamaged => "Copilots Eyebrow Window damaged",
            Self::MlsGlideSlopeNum1AntennaDamaged => "MLS Glide Slope #1 Antenna damaged",
            Self::MlsGlideSlopeNum2AntennaDamaged => "MLS Glide Slope #2 Antenna damaged",
            Self::IlsGlideNum1SlopeAntennaDamaged => "ILS Glide #1 Slope Antenna damaged",
            Self::IlsGlideNum2SlopeAntennaDamaged => "ILS Glide #2 Slope Antenna damaged",
            Self::SkeOmniAntennaDamaged => "SKE OMNI Antenna damaged",
            Self::SkeDirectionalAntennaDamaged => "SKE Directional Antenna damaged",
            Self::WeatherRadarAntennaDamaged => "Weather Radar Antenna damaged",
            Self::ComNum1Arc210AntennaDamaged => "Com #1 ARC 210 Antenna damaged",
            Self::TacanAntennaDamaged => "TACAN Antenna damaged",
            Self::MlsAntennaDamaged => "MLS Antenna damaged",
            Self::AfSatcomAntennaDamaged => "AF SATCOM Antenna damaged",
            Self::AeroISatcomAntennaDamaged => "AERO-I SATCOM Antenna damaged",
            Self::AeroHSatcomAntennaDamaged => "AERO-H SATCOM Antenna damaged",
            Self::UhfSatcomAntennaDamaged => "UHF SATCOM Antenna damaged",
            Self::HmsaAntennaDamaged => "HMSA Antenna damaged",
            Self::IffAntennaDamaged => "IFF Antenna damaged",
            Self::LeftSideLandingTaxiLightDamaged => "Left Side Landing/Taxi Light damaged",
            Self::RightSideLandingTaxiLightDamaged => "Right Side Landing/Taxi Light damaged",
            Self::LeftSideRunwayTurnoffLightDamaged => "Left Side Runway Turnoff Light damaged",
            Self::RightSideRunwayTurnoffLightDamaged => "Right Side Runway Turnoff Light damaged",
            Self::LeftSideFormationLightDamaged => "Left Side Formation Light damaged",
            Self::RightSideFormationLightDamaged => "Right Side Formation Light damaged",
            Self::LeftSideNacelleScanningLightDamaged => "Left Side Nacelle Scanning Light damaged",
            Self::RightSideNacelleScanningLightDamaged => "Right Side Nacelle Scanning Light damaged",
            Self::CopilotPitotStaticProbeNum1Damaged => "Copilot Pitot Static Probe #1 damaged",
            Self::CopilotPitotStaticProbeNum2Damaged => "Copilot Pitot Static Probe #2 damaged",
            Self::PilotPitotStaticProbeNum1Damaged => "Pilot Pitot Static Probe #1 damaged",
            Self::PilotPitotStaticProbeNum2Damaged => "Pilot Pitot Static Probe #2 damaged",
            Self::TotalAirTemperatureProbeNum1Damaged => "Total Air Temperature Probe #1 damaged",
            Self::TotalAirTemperatureProbeNum2Damaged => "Total Air Temperature Probe #2 damaged",
            Self::AngleOfAttackSensorNum1Damaged => "Angle of Attack Sensor #1 damaged",
            Self::AngleOfAttackSensorNum2Damaged => "Angle of Attack Sensor #2 damaged",
            Self::AngleOfAttackSensorNum3Damaged => "Angle of Attack Sensor #3 damaged",
            Self::AngleOfAttackSensorNum4Damaged => "Angle of Attack Sensor #4 damaged",
            Self::AngleOfAttackSensorNum5Damaged => "Angle of Attack Sensor #5 damaged",
            Self::AngleOfAttackSensorNum6Damaged => "Angle of Attack Sensor #6 damaged",
            Self::LeftSideSpoilerDamaged => "Left Side Spoiler damaged",
            Self::RightSideSpoilerDamaged => "Right Side Spoiler damaged",
            Self::UpperTcasAntenna => "Upper TCAS antenna (KC-135 R/T) damaged",
            Self::BoomNozzleHasClearedTheReceiversRefuelingReceptacle => "Boom nozzle has cleared the receiver's refueling receptacle",
        }
    }
}


impl Marshal for CollisionType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CollisionType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Inelastic))
    }
}

impl PduSize for CollisionType {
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
        let original = CollisionType::Inelastic;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = CollisionType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CollisionType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CollisionType::Inelastic);
    }
}
