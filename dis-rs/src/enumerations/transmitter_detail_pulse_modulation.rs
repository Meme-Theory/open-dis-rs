use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Transmitter-Detail-Pulse Modulation [UID 160] (SISO-REF-010 uid 160)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TransmitterDetailPulseModulation {
    #[default]
    Other = 0,
    Pulse = 1,
    XBandTacanPulse = 2,
    YBandTacanPulse = 3,
}

impl TransmitterDetailPulseModulation {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Pulse),
            2 => Some(Self::XBandTacanPulse),
            3 => Some(Self::YBandTacanPulse),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Pulse => "Pulse",
            Self::XBandTacanPulse => "X Band TACAN Pulse",
            Self::YBandTacanPulse => "Y Band TACAN Pulse",
        }
    }
}


impl Marshal for TransmitterDetailPulseModulation {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TransmitterDetailPulseModulation {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for TransmitterDetailPulseModulation {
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
        let original = TransmitterDetailPulseModulation::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TransmitterDetailPulseModulation::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TransmitterDetailPulseModulation::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TransmitterDetailPulseModulation::Other);
    }
}
