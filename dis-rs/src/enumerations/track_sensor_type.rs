use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Track Sensor Type [UID 776] (SISO-REF-010 uid 776)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TrackSensorType {
    #[default]
    NoStatement = 0,
    Television = 1,
    Infrared = 2,
    EwSupport = 3,
    JamStrobe = 4,
    Visual = 5,
    Radar = 6,
    Arm = 7,
    LaserDetector = 8,
    RadarWarning = 9,
    SensorFusion = 10,
    PassiveRadar = 11,
}

impl TrackSensorType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Television),
            2 => Some(Self::Infrared),
            3 => Some(Self::EwSupport),
            4 => Some(Self::JamStrobe),
            5 => Some(Self::Visual),
            6 => Some(Self::Radar),
            7 => Some(Self::Arm),
            8 => Some(Self::LaserDetector),
            9 => Some(Self::RadarWarning),
            10 => Some(Self::SensorFusion),
            11 => Some(Self::PassiveRadar),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::Television => "Television",
            Self::Infrared => "Infrared",
            Self::EwSupport => "EW Support",
            Self::JamStrobe => "JAM Strobe",
            Self::Visual => "Visual",
            Self::Radar => "Radar",
            Self::Arm => "ARM",
            Self::LaserDetector => "Laser detector",
            Self::RadarWarning => "Radar warning",
            Self::SensorFusion => "Sensor Fusion",
            Self::PassiveRadar => "Passive Radar",
        }
    }
}


impl Marshal for TrackSensorType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TrackSensorType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for TrackSensorType {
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
        let original = TrackSensorType::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TrackSensorType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TrackSensorType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TrackSensorType::NoStatement);
    }
}
