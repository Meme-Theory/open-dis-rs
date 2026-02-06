use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Emitter System Function [UID 76] (SISO-REF-010 uid 76)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EmitterSystemFunction {
    #[default]
    Other = 0,
    MultiFunction = 1,
    EarlyWarningSurveillance = 2,
    HeightFinder = 3,
    FireControl = 4,
    AcquisitionDetection = 5,
    Tracker = 6,
    GuidanceIllumination = 7,
    FiringPointLaunchPointLocation = 8,
    RangeOnly = 9,
    RadarAltimeter = 10,
    Imaging = 11,
    MotionDetection = 12,
    Navigation = 13,
    WeatherMeteorological = 14,
    Instrumentation = 15,
    IdentificationClassification = 16,
    Aaa = 17,
    AirSearchBomb = 18,
    AirIntercept = 19,
    Altimeter = 20,
    AirMapping = 21,
    AirTrafficControl = 22,
    Beacon = 23,
    BattlefieldSurveillance = 24,
    GroundControlApproach = 25,
    GroundControlIntercept = 26,
    CoastalSurveillance = 27,
    DecoyMimic = 28,
    DataTransmission = 29,
    EarthSurveillance = 30,
    GunLayBeacon = 31,
    GroundMapping = 32,
    HarborSurveillance = 33,
    Iff = 34,
    Ils = 35,
    IonosphericSound = 36,
    Interrogator = 37,
    BarrageJamming = 38,
    ClickJamming = 39,
    DeceptiveJamming = 40,
    FrequencySweptJamming = 41,
    Jammer = 42,
    NoiseJamming = 43,
    PulsedJamming = 44,
    RepeaterJamming = 45,
    SpotNoiseJamming = 46,
    MissileAcquisition = 47,
    MissileDownlink = 48,
    Meteorological = 49,
    Space = 50,
    SurfaceSearch = 51,
    ShellTracking = 52,
    Television = 56,
    Unknown = 57,
    VideoRemoting = 58,
    ExperimentalOrTraining = 59,
    MissileGuidance = 60,
    MissileHoming = 61,
    MissileTracking = 62,
    JammingNoise = 64,
    JammingDeception = 65,
    Decoy = 66,
    NavigationDistanceMeasuringEquipment = 71,
    TerrainFollowing = 72,
    WeatherAvoidance = 73,
    ProximityFuse = 74,
    Instrumentation2 = 75,
    Radiosonde = 76,
    Sonobuoy = 77,
    BathythermalSensor = 78,
    TowedCounterMeasure = 79,
    DippingSonar = 80,
    TowedAcousticSensor = 81,
    WeaponNonLethal = 96,
    WeaponLethal = 97,
    TestEquipment = 98,
    AcquisitionTrack = 99,
    TrackGuidance = 100,
    GuidanceIlluminationTrackAcquisition = 101,
    SearchAcquisition = 102,
    Dropsonde = 103,
}

impl EmitterSystemFunction {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::MultiFunction),
            2 => Some(Self::EarlyWarningSurveillance),
            3 => Some(Self::HeightFinder),
            4 => Some(Self::FireControl),
            5 => Some(Self::AcquisitionDetection),
            6 => Some(Self::Tracker),
            7 => Some(Self::GuidanceIllumination),
            8 => Some(Self::FiringPointLaunchPointLocation),
            9 => Some(Self::RangeOnly),
            10 => Some(Self::RadarAltimeter),
            11 => Some(Self::Imaging),
            12 => Some(Self::MotionDetection),
            13 => Some(Self::Navigation),
            14 => Some(Self::WeatherMeteorological),
            15 => Some(Self::Instrumentation),
            16 => Some(Self::IdentificationClassification),
            17 => Some(Self::Aaa),
            18 => Some(Self::AirSearchBomb),
            19 => Some(Self::AirIntercept),
            20 => Some(Self::Altimeter),
            21 => Some(Self::AirMapping),
            22 => Some(Self::AirTrafficControl),
            23 => Some(Self::Beacon),
            24 => Some(Self::BattlefieldSurveillance),
            25 => Some(Self::GroundControlApproach),
            26 => Some(Self::GroundControlIntercept),
            27 => Some(Self::CoastalSurveillance),
            28 => Some(Self::DecoyMimic),
            29 => Some(Self::DataTransmission),
            30 => Some(Self::EarthSurveillance),
            31 => Some(Self::GunLayBeacon),
            32 => Some(Self::GroundMapping),
            33 => Some(Self::HarborSurveillance),
            34 => Some(Self::Iff),
            35 => Some(Self::Ils),
            36 => Some(Self::IonosphericSound),
            37 => Some(Self::Interrogator),
            38 => Some(Self::BarrageJamming),
            39 => Some(Self::ClickJamming),
            40 => Some(Self::DeceptiveJamming),
            41 => Some(Self::FrequencySweptJamming),
            42 => Some(Self::Jammer),
            43 => Some(Self::NoiseJamming),
            44 => Some(Self::PulsedJamming),
            45 => Some(Self::RepeaterJamming),
            46 => Some(Self::SpotNoiseJamming),
            47 => Some(Self::MissileAcquisition),
            48 => Some(Self::MissileDownlink),
            49 => Some(Self::Meteorological),
            50 => Some(Self::Space),
            51 => Some(Self::SurfaceSearch),
            52 => Some(Self::ShellTracking),
            56 => Some(Self::Television),
            57 => Some(Self::Unknown),
            58 => Some(Self::VideoRemoting),
            59 => Some(Self::ExperimentalOrTraining),
            60 => Some(Self::MissileGuidance),
            61 => Some(Self::MissileHoming),
            62 => Some(Self::MissileTracking),
            64 => Some(Self::JammingNoise),
            65 => Some(Self::JammingDeception),
            66 => Some(Self::Decoy),
            71 => Some(Self::NavigationDistanceMeasuringEquipment),
            72 => Some(Self::TerrainFollowing),
            73 => Some(Self::WeatherAvoidance),
            74 => Some(Self::ProximityFuse),
            75 => Some(Self::Instrumentation2),
            76 => Some(Self::Radiosonde),
            77 => Some(Self::Sonobuoy),
            78 => Some(Self::BathythermalSensor),
            79 => Some(Self::TowedCounterMeasure),
            80 => Some(Self::DippingSonar),
            81 => Some(Self::TowedAcousticSensor),
            96 => Some(Self::WeaponNonLethal),
            97 => Some(Self::WeaponLethal),
            98 => Some(Self::TestEquipment),
            99 => Some(Self::AcquisitionTrack),
            100 => Some(Self::TrackGuidance),
            101 => Some(Self::GuidanceIlluminationTrackAcquisition),
            102 => Some(Self::SearchAcquisition),
            103 => Some(Self::Dropsonde),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::MultiFunction => "Multi-function",
            Self::EarlyWarningSurveillance => "Early Warning/Surveillance",
            Self::HeightFinder => "Height Finder",
            Self::FireControl => "Fire Control",
            Self::AcquisitionDetection => "Acquisition/Detection",
            Self::Tracker => "Tracker",
            Self::GuidanceIllumination => "Guidance/Illumination",
            Self::FiringPointLaunchPointLocation => "Firing point/launch point location",
            Self::RangeOnly => "Range-Only",
            Self::RadarAltimeter => "Radar Altimeter",
            Self::Imaging => "Imaging",
            Self::MotionDetection => "Motion Detection",
            Self::Navigation => "Navigation",
            Self::WeatherMeteorological => "Weather / Meteorological",
            Self::Instrumentation => "Instrumentation",
            Self::IdentificationClassification => "Identification/Classification (including IFF)",
            Self::Aaa => "AAA (Anti-Aircraft Artillery) Fire Control",
            Self::AirSearchBomb => "Air Search/Bomb",
            Self::AirIntercept => "Air Intercept",
            Self::Altimeter => "Altimeter",
            Self::AirMapping => "Air Mapping",
            Self::AirTrafficControl => "Air Traffic Control",
            Self::Beacon => "Beacon",
            Self::BattlefieldSurveillance => "Battlefield Surveillance",
            Self::GroundControlApproach => "Ground Control Approach",
            Self::GroundControlIntercept => "Ground Control Intercept",
            Self::CoastalSurveillance => "Coastal Surveillance",
            Self::DecoyMimic => "Decoy/Mimic",
            Self::DataTransmission => "Data Transmission",
            Self::EarthSurveillance => "Earth Surveillance",
            Self::GunLayBeacon => "Gun Lay Beacon",
            Self::GroundMapping => "Ground Mapping",
            Self::HarborSurveillance => "Harbor Surveillance",
            Self::Iff => "IFF (Identify Friend or Foe)",
            Self::Ils => "ILS (Instrument Landing System)",
            Self::IonosphericSound => "Ionospheric Sound",
            Self::Interrogator => "Interrogator",
            Self::BarrageJamming => "Barrage Jamming",
            Self::ClickJamming => "Click Jamming",
            Self::DeceptiveJamming => "Deceptive Jamming",
            Self::FrequencySweptJamming => "Frequency Swept Jamming",
            Self::Jammer => "Jammer",
            Self::NoiseJamming => "Noise Jamming",
            Self::PulsedJamming => "Pulsed Jamming",
            Self::RepeaterJamming => "Repeater Jamming",
            Self::SpotNoiseJamming => "Spot Noise Jamming",
            Self::MissileAcquisition => "Missile Acquisition",
            Self::MissileDownlink => "Missile Downlink",
            Self::Meteorological => "Meteorological",
            Self::Space => "Space",
            Self::SurfaceSearch => "Surface Search",
            Self::ShellTracking => "Shell Tracking",
            Self::Television => "Television",
            Self::Unknown => "Unknown",
            Self::VideoRemoting => "Video Remoting",
            Self::ExperimentalOrTraining => "Experimental or Training",
            Self::MissileGuidance => "Missile Guidance",
            Self::MissileHoming => "Missile Homing",
            Self::MissileTracking => "Missile Tracking",
            Self::JammingNoise => "Jamming, noise",
            Self::JammingDeception => "Jamming, deception",
            Self::Decoy => "Decoy",
            Self::NavigationDistanceMeasuringEquipment => "Navigation/Distance Measuring Equipment",
            Self::TerrainFollowing => "Terrain Following",
            Self::WeatherAvoidance => "Weather Avoidance",
            Self::ProximityFuse => "Proximity Fuse",
            Self::Instrumentation2 => "Instrumentation",
            Self::Radiosonde => "Radiosonde",
            Self::Sonobuoy => "Sonobuoy",
            Self::BathythermalSensor => "Bathythermal Sensor",
            Self::TowedCounterMeasure => "Towed Counter Measure",
            Self::DippingSonar => "Dipping Sonar",
            Self::TowedAcousticSensor => "Towed Acoustic Sensor",
            Self::WeaponNonLethal => "Weapon, non-lethal",
            Self::WeaponLethal => "Weapon, lethal",
            Self::TestEquipment => "Test Equipment",
            Self::AcquisitionTrack => "Acquisition Track",
            Self::TrackGuidance => "Track Guidance",
            Self::GuidanceIlluminationTrackAcquisition => "Guidance Illumination Track Acquisition",
            Self::SearchAcquisition => "Search Acquisition",
            Self::Dropsonde => "Dropsonde",
        }
    }
}


impl Marshal for EmitterSystemFunction {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EmitterSystemFunction {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for EmitterSystemFunction {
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
        let original = EmitterSystemFunction::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EmitterSystemFunction::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EmitterSystemFunction::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EmitterSystemFunction::Other);
    }
}
