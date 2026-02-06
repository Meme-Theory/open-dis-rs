use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// DIS-Protocol Family [UID 5] (SISO-REF-010 uid 5)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ProtocolFamily {
    #[default]
    Other = 0,
    EntityInformationInteraction = 1,
    Warfare = 2,
    Logistics = 3,
    RadioCommunications = 4,
    SimulationManagement = 5,
    DistributedEmissionRegeneration = 6,
    EntityManagement = 7,
    Minefield = 8,
    SyntheticEnvironment = 9,
    SimulationManagementWithReliability = 10,
    LiveEntity = 11,
    NonRealTime = 12,
    InformationOperations = 13,
}

impl ProtocolFamily {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::EntityInformationInteraction),
            2 => Some(Self::Warfare),
            3 => Some(Self::Logistics),
            4 => Some(Self::RadioCommunications),
            5 => Some(Self::SimulationManagement),
            6 => Some(Self::DistributedEmissionRegeneration),
            7 => Some(Self::EntityManagement),
            8 => Some(Self::Minefield),
            9 => Some(Self::SyntheticEnvironment),
            10 => Some(Self::SimulationManagementWithReliability),
            11 => Some(Self::LiveEntity),
            12 => Some(Self::NonRealTime),
            13 => Some(Self::InformationOperations),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::EntityInformationInteraction => "Entity Information/Interaction",
            Self::Warfare => "Warfare",
            Self::Logistics => "Logistics",
            Self::RadioCommunications => "Radio Communications",
            Self::SimulationManagement => "Simulation Management",
            Self::DistributedEmissionRegeneration => "Distributed Emission Regeneration",
            Self::EntityManagement => "Entity Management",
            Self::Minefield => "Minefield",
            Self::SyntheticEnvironment => "Synthetic Environment",
            Self::SimulationManagementWithReliability => "Simulation Management with Reliability",
            Self::LiveEntity => "Live Entity (LE) Information/Interaction",
            Self::NonRealTime => "Non-Real-Time",
            Self::InformationOperations => "Information Operations",
        }
    }
}


impl Marshal for ProtocolFamily {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ProtocolFamily {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for ProtocolFamily {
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
        let original = ProtocolFamily::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ProtocolFamily::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ProtocolFamily::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ProtocolFamily::Other);
    }
}
