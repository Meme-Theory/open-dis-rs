use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Service Request-Service Type Requested [UID 63] (SISO-REF-010 uid 63)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ServiceRequestServiceTypeRequested {
    #[default]
    Other = 0,
    Resupply = 1,
    Repair = 2,
    AerialRefuelingHighFidelity = 3,
    AerialRefuelingLowFidelity = 4,
}

impl ServiceRequestServiceTypeRequested {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Resupply),
            2 => Some(Self::Repair),
            3 => Some(Self::AerialRefuelingHighFidelity),
            4 => Some(Self::AerialRefuelingLowFidelity),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Resupply => "Resupply",
            Self::Repair => "Repair",
            Self::AerialRefuelingHighFidelity => "Aerial Refueling High Fidelity",
            Self::AerialRefuelingLowFidelity => "Aerial Refueling Low Fidelity",
        }
    }
}


impl Marshal for ServiceRequestServiceTypeRequested {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ServiceRequestServiceTypeRequested {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for ServiceRequestServiceTypeRequested {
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
        let original = ServiceRequestServiceTypeRequested::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ServiceRequestServiceTypeRequested::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ServiceRequestServiceTypeRequested::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ServiceRequestServiceTypeRequested::Other);
    }
}
