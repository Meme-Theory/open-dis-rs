use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// T/I Link Type [UID 370] (SISO-REF-010 uid 370)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TILinkType {
    #[default]
    NotUsed = 0,
    GroundInitiatedCommunicationsB = 1,
    AutomaticDependentSurveillance = 2,
    GlobalNavigationSatelliteSystem = 3,
    DataLinkInitiationCapability = 4,
    AircraftCommunicationsAddressingAndReportingSystem = 5,
    AtcCommunicationsManagement = 6,
    VhfDigitalLink = 7,
    AeronauticalTelecommunicationNetwork = 8,
    ModeSelect = 9,
    AirborneCollisionAvoidanceSystems = 10,
    TrafficCollisionAvoidanceSystems = 11,
    AutomaticDependentSurveillanceB = 12,
}

impl TILinkType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotUsed),
            1 => Some(Self::GroundInitiatedCommunicationsB),
            2 => Some(Self::AutomaticDependentSurveillance),
            3 => Some(Self::GlobalNavigationSatelliteSystem),
            4 => Some(Self::DataLinkInitiationCapability),
            5 => Some(Self::AircraftCommunicationsAddressingAndReportingSystem),
            6 => Some(Self::AtcCommunicationsManagement),
            7 => Some(Self::VhfDigitalLink),
            8 => Some(Self::AeronauticalTelecommunicationNetwork),
            9 => Some(Self::ModeSelect),
            10 => Some(Self::AirborneCollisionAvoidanceSystems),
            11 => Some(Self::TrafficCollisionAvoidanceSystems),
            12 => Some(Self::AutomaticDependentSurveillanceB),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotUsed => "Not Used",
            Self::GroundInitiatedCommunicationsB => "Ground Initiated Communications B (GICB)",
            Self::AutomaticDependentSurveillance => "Automatic Dependent Surveillance (ADS)",
            Self::GlobalNavigationSatelliteSystem => "Global Navigation Satellite System (GNSS)",
            Self::DataLinkInitiationCapability => "Data Link Initiation Capability (DLIC)",
            Self::AircraftCommunicationsAddressingAndReportingSystem => "Aircraft Communications Addressing and Reporting System (ACARS)",
            Self::AtcCommunicationsManagement => "ATC Communications Management (ACM)",
            Self::VhfDigitalLink => "VHF Digital Link (VDL)",
            Self::AeronauticalTelecommunicationNetwork => "Aeronautical Telecommunication Network (ATN)",
            Self::ModeSelect => "Mode Select (S)",
            Self::AirborneCollisionAvoidanceSystems => "Airborne Collision Avoidance Systems (ACAS)",
            Self::TrafficCollisionAvoidanceSystems => "Traffic Collision Avoidance Systems (TCAS)",
            Self::AutomaticDependentSurveillanceB => "Automatic Dependent Surveillance-B (ADS-B)",
        }
    }
}


impl Marshal for TILinkType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TILinkType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotUsed))
    }
}

impl PduSize for TILinkType {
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
        let original = TILinkType::NotUsed;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TILinkType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TILinkType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TILinkType::NotUsed);
    }
}
