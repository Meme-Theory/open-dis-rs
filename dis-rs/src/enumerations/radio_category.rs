use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Radio Category [UID 22] (SISO-REF-010 uid 22)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum RadioCategory {
    #[default]
    Other = 0,
    VoiceTransmissionReception = 1,
    DataLinkTransmissionReception = 2,
    VoiceAndDataLinkTransmissionReception = 3,
    InstrumentedLandingSystem = 4,
    InstrumentedLandingSystem2 = 5,
    InstrumentedLandingSystem3 = 6,
    InstrumentedLandingSystem4 = 7,
    InstrumentedLandingSystem5 = 8,
    InstrumentedLandingSystemIlsReceiver = 9,
    TacticalAirNavigationTacanTransmitter = 10,
    TacticalAirNavigationTacanReceiver = 11,
    TacticalAirNavigationTacanTransmitterReceiver = 12,
    VariableOmniRangingVorTransmitter = 13,
    VariableOmniRangingVorWithDistanceMeasuringEquipmentDme = 14,
    CombinedVorIlsReceiver = 15,
    CombinedVorAndTacan = 16,
    NonDirectionalBeacon = 17,
    NonDirectionalBeacon2 = 18,
    NonDirectionalBeaconNdbWithDistanceMeasuringEquipment = 19,
    DistanceMeasuringEquipment = 20,
    Link16Terminal = 21,
    Link11Terminal = 22,
    Link11bTerminal = 23,
    EplrsSadlTerminal = 24,
    F22IntraFlightDataLink = 25,
    F35MultifunctionAdvancedDataLink = 26,
    SincgarsTerminal = 27,
    LBandSatcomTerminal = 28,
    IbsTerminal = 29,
    Gps = 30,
    TacticalVideo = 31,
    AirToAirMissileDatalink = 32,
    Link16SurrogateForNonNatoTdlTerminal = 33,
    Mq19CBandLosDatalink = 34,
    Mq19KuBandSatcomDatalink = 35,
    AirToGroundWeaponDatalink = 36,
    AutomaticIdentificationSystem = 37,
    JpalsDataLink = 38,
    CombatSearchAndRescue = 40,
    CounterUnmannedAircraftSystem = 41,
    EmergencyPositionIndicatingRadioBeacons = 42,
    ElectronicAttackSystems = 50,
    TacticalTargetingNetworkTechnology = 51,
}

impl RadioCategory {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::VoiceTransmissionReception),
            2 => Some(Self::DataLinkTransmissionReception),
            3 => Some(Self::VoiceAndDataLinkTransmissionReception),
            4 => Some(Self::InstrumentedLandingSystem),
            5 => Some(Self::InstrumentedLandingSystem2),
            6 => Some(Self::InstrumentedLandingSystem3),
            7 => Some(Self::InstrumentedLandingSystem4),
            8 => Some(Self::InstrumentedLandingSystem5),
            9 => Some(Self::InstrumentedLandingSystemIlsReceiver),
            10 => Some(Self::TacticalAirNavigationTacanTransmitter),
            11 => Some(Self::TacticalAirNavigationTacanReceiver),
            12 => Some(Self::TacticalAirNavigationTacanTransmitterReceiver),
            13 => Some(Self::VariableOmniRangingVorTransmitter),
            14 => Some(Self::VariableOmniRangingVorWithDistanceMeasuringEquipmentDme),
            15 => Some(Self::CombinedVorIlsReceiver),
            16 => Some(Self::CombinedVorAndTacan),
            17 => Some(Self::NonDirectionalBeacon),
            18 => Some(Self::NonDirectionalBeacon2),
            19 => Some(Self::NonDirectionalBeaconNdbWithDistanceMeasuringEquipment),
            20 => Some(Self::DistanceMeasuringEquipment),
            21 => Some(Self::Link16Terminal),
            22 => Some(Self::Link11Terminal),
            23 => Some(Self::Link11bTerminal),
            24 => Some(Self::EplrsSadlTerminal),
            25 => Some(Self::F22IntraFlightDataLink),
            26 => Some(Self::F35MultifunctionAdvancedDataLink),
            27 => Some(Self::SincgarsTerminal),
            28 => Some(Self::LBandSatcomTerminal),
            29 => Some(Self::IbsTerminal),
            30 => Some(Self::Gps),
            31 => Some(Self::TacticalVideo),
            32 => Some(Self::AirToAirMissileDatalink),
            33 => Some(Self::Link16SurrogateForNonNatoTdlTerminal),
            34 => Some(Self::Mq19CBandLosDatalink),
            35 => Some(Self::Mq19KuBandSatcomDatalink),
            36 => Some(Self::AirToGroundWeaponDatalink),
            37 => Some(Self::AutomaticIdentificationSystem),
            38 => Some(Self::JpalsDataLink),
            40 => Some(Self::CombatSearchAndRescue),
            41 => Some(Self::CounterUnmannedAircraftSystem),
            42 => Some(Self::EmergencyPositionIndicatingRadioBeacons),
            50 => Some(Self::ElectronicAttackSystems),
            51 => Some(Self::TacticalTargetingNetworkTechnology),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::VoiceTransmissionReception => "Voice Transmission/Reception",
            Self::DataLinkTransmissionReception => "Data Link Transmission/Reception",
            Self::VoiceAndDataLinkTransmissionReception => "Voice and Data Link Transmission/Reception",
            Self::InstrumentedLandingSystem => "Instrumented Landing System (ILS) Glideslope Transmitter",
            Self::InstrumentedLandingSystem2 => "Instrumented Landing System (ILS) Localizer Transmitter",
            Self::InstrumentedLandingSystem3 => "Instrumented Landing System (ILS) Outer Marker Beacon",
            Self::InstrumentedLandingSystem4 => "Instrumented Landing System (ILS) Middle Marker Beacon",
            Self::InstrumentedLandingSystem5 => "Instrumented Landing System (ILS) Inner Marker Beacon",
            Self::InstrumentedLandingSystemIlsReceiver => "Instrumented Landing System (ILS) Receiver (Platform Radio)",
            Self::TacticalAirNavigationTacanTransmitter => "Tactical Air Navigation (TACAN) Transmitter (Ground Fixed Equipment)",
            Self::TacticalAirNavigationTacanReceiver => "Tactical Air Navigation (TACAN) Receiver (Moving Platform Equipment)",
            Self::TacticalAirNavigationTacanTransmitterReceiver => "Tactical Air Navigation (TACAN) Transmitter/Receiver (Moving Platform Equipment)",
            Self::VariableOmniRangingVorTransmitter => "Variable Omni-Ranging (VOR) Transmitter (Ground Fixed Equipment)",
            Self::VariableOmniRangingVorWithDistanceMeasuringEquipmentDme => "Variable Omni-Ranging (VOR) with Distance Measuring Equipment (DME) Transmitter (Ground Fixed Equipment)",
            Self::CombinedVorIlsReceiver => "Combined VOR/ILS Receiver (Moving Platform Equipment)",
            Self::CombinedVorAndTacan => "Combined VOR & TACAN (VORTAC) Transmitter",
            Self::NonDirectionalBeacon => "Non-Directional Beacon (NDB) Transmitter",
            Self::NonDirectionalBeacon2 => "Non-Directional Beacon (NDB) Receiver",
            Self::NonDirectionalBeaconNdbWithDistanceMeasuringEquipment => "Non-Directional Beacon (NDB) with Distance Measuring Equipment (DME) Transmitter",
            Self::DistanceMeasuringEquipment => "Distance Measuring Equipment (DME)",
            Self::Link16Terminal => "Link 16 Terminal",
            Self::Link11Terminal => "Link 11 Terminal",
            Self::Link11bTerminal => "Link 11B Terminal",
            Self::EplrsSadlTerminal => "EPLRS/SADL Terminal",
            Self::F22IntraFlightDataLink => "F-22 Intra-Flight Data Link (IFDL)",
            Self::F35MultifunctionAdvancedDataLink => "F-35 Multifunction Advanced Data Link (MADL)",
            Self::SincgarsTerminal => "SINCGARS Terminal",
            Self::LBandSatcomTerminal => "L-Band SATCOM Terminal",
            Self::IbsTerminal => "IBS Terminal",
            Self::Gps => "GPS",
            Self::TacticalVideo => "Tactical Video",
            Self::AirToAirMissileDatalink => "Air-to-Air Missile Datalink",
            Self::Link16SurrogateForNonNatoTdlTerminal => "Link 16 Surrogate for Non-NATO TDL Terminal",
            Self::Mq19CBandLosDatalink => "MQ-1/9 C-Band LOS Datalink",
            Self::Mq19KuBandSatcomDatalink => "MQ-1/9 Ku-Band SATCOM Datalink",
            Self::AirToGroundWeaponDatalink => "Air-to-Ground Weapon Datalink",
            Self::AutomaticIdentificationSystem => "Automatic Identification System (AIS)",
            Self::JpalsDataLink => "JPALS Data Link",
            Self::CombatSearchAndRescue => "Combat Search and Rescue (CSAR) Radio",
            Self::CounterUnmannedAircraftSystem => "Counter Unmanned Aircraft System (C-UAS) Radio",
            Self::EmergencyPositionIndicatingRadioBeacons => "Emergency Position-Indicating Radio Beacons (EPIRB)",
            Self::ElectronicAttackSystems => "Electronic Attack Systems",
            Self::TacticalTargetingNetworkTechnology => "Tactical Targeting Network Technology (TTNT)",
        }
    }
}


impl Marshal for RadioCategory {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for RadioCategory {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for RadioCategory {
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
        let original = RadioCategory::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = RadioCategory::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = RadioCategory::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, RadioCategory::Other);
    }
}
