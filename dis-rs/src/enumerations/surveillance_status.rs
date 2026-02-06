use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Surveillance/Status [UID 365] (SISO-REF-010 uid 365)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SurveillanceStatus {
    #[default]
    NoInformation = 0,
    EmergencyLossOfCommunications = 1,
    Spi = 2,
    AtcrbsCodeChange = 3,
}

impl SurveillanceStatus {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoInformation),
            1 => Some(Self::EmergencyLossOfCommunications),
            2 => Some(Self::Spi),
            3 => Some(Self::AtcrbsCodeChange),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoInformation => "No Information",
            Self::EmergencyLossOfCommunications => "Emergency/Loss of Communications",
            Self::Spi => "SPI",
            Self::AtcrbsCodeChange => "ATCRBS Code Change",
        }
    }
}


impl Marshal for SurveillanceStatus {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SurveillanceStatus {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoInformation))
    }
}

impl PduSize for SurveillanceStatus {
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
        let original = SurveillanceStatus::NoInformation;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SurveillanceStatus::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SurveillanceStatus::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SurveillanceStatus::NoInformation);
    }
}
