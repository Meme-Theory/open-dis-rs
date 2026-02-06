use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Application Type [UID 628] (SISO-REF-010 uid 628)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ApplicationType {
    #[default]
    Other = 0,
    ResourceManager = 1,
    SimulationManager = 2,
    Gateway = 3,
    Stealth = 4,
    TacticalInternetInterface = 5,
}

impl ApplicationType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::ResourceManager),
            2 => Some(Self::SimulationManager),
            3 => Some(Self::Gateway),
            4 => Some(Self::Stealth),
            5 => Some(Self::TacticalInternetInterface),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::ResourceManager => "Resource Manager",
            Self::SimulationManager => "Simulation Manager",
            Self::Gateway => "Gateway",
            Self::Stealth => "Stealth",
            Self::TacticalInternetInterface => "Tactical Internet Interface",
        }
    }
}


impl Marshal for ApplicationType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ApplicationType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for ApplicationType {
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
        let original = ApplicationType::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ApplicationType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ApplicationType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ApplicationType::Other);
    }
}
