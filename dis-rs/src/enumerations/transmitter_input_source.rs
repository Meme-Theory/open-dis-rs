use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Transmitter-Input Source [UID 165] (SISO-REF-010 uid 165)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TransmitterInputSource {
    #[default]
    Other = 0,
    Pilot = 1,
    Copilot = 2,
    FirstOfficer = 3,
    Driver = 4,
    Loader = 5,
    Gunner = 6,
    Commander = 7,
    DigitalDataDevice = 8,
    Intercom = 9,
    AudioJammer = 10,
    DataJammer = 11,
    GpsJammer = 12,
    GpsMeaconer = 13,
    SatcomUplinkJammer = 14,
    CrewObserver1 = 15,
    CrewObserver2 = 16,
    AerialRefuelingOfficer = 17,
    AerialRefuelingOfficerInstructor = 18,
}

impl TransmitterInputSource {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Pilot),
            2 => Some(Self::Copilot),
            3 => Some(Self::FirstOfficer),
            4 => Some(Self::Driver),
            5 => Some(Self::Loader),
            6 => Some(Self::Gunner),
            7 => Some(Self::Commander),
            8 => Some(Self::DigitalDataDevice),
            9 => Some(Self::Intercom),
            10 => Some(Self::AudioJammer),
            11 => Some(Self::DataJammer),
            12 => Some(Self::GpsJammer),
            13 => Some(Self::GpsMeaconer),
            14 => Some(Self::SatcomUplinkJammer),
            15 => Some(Self::CrewObserver1),
            16 => Some(Self::CrewObserver2),
            17 => Some(Self::AerialRefuelingOfficer),
            18 => Some(Self::AerialRefuelingOfficerInstructor),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Pilot => "Pilot",
            Self::Copilot => "Copilot",
            Self::FirstOfficer => "First Officer",
            Self::Driver => "Driver",
            Self::Loader => "Loader",
            Self::Gunner => "Gunner",
            Self::Commander => "Commander",
            Self::DigitalDataDevice => "Digital Data Device",
            Self::Intercom => "Intercom",
            Self::AudioJammer => "Audio Jammer",
            Self::DataJammer => "Data Jammer",
            Self::GpsJammer => "GPS Jammer",
            Self::GpsMeaconer => "GPS Meaconer",
            Self::SatcomUplinkJammer => "SATCOM Uplink Jammer",
            Self::CrewObserver1 => "Crew Observer 1",
            Self::CrewObserver2 => "Crew Observer 2",
            Self::AerialRefuelingOfficer => "Aerial Refueling Officer (ARO)",
            Self::AerialRefuelingOfficerInstructor => "Aerial Refueling Officer Instructor (AROI)",
        }
    }
}


impl Marshal for TransmitterInputSource {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TransmitterInputSource {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for TransmitterInputSource {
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
        let original = TransmitterInputSource::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TransmitterInputSource::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TransmitterInputSource::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TransmitterInputSource::Other);
    }
}
