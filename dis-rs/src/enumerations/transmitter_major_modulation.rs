use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Transmitter-Major Modulation [UID 155] (SISO-REF-010 uid 155)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TransmitterMajorModulation {
    #[default]
    NoStatement = 0,
    Amplitude = 1,
    AmplitudeAndAngle = 2,
    Angle = 3,
    Combination = 4,
    Pulse = 5,
    Unmodulated = 6,
    CarrierPhaseShiftModulation = 7,
    Satcom = 8,
}

impl TransmitterMajorModulation {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Amplitude),
            2 => Some(Self::AmplitudeAndAngle),
            3 => Some(Self::Angle),
            4 => Some(Self::Combination),
            5 => Some(Self::Pulse),
            6 => Some(Self::Unmodulated),
            7 => Some(Self::CarrierPhaseShiftModulation),
            8 => Some(Self::Satcom),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::Amplitude => "Amplitude",
            Self::AmplitudeAndAngle => "Amplitude and Angle",
            Self::Angle => "Angle",
            Self::Combination => "Combination",
            Self::Pulse => "Pulse",
            Self::Unmodulated => "Unmodulated",
            Self::CarrierPhaseShiftModulation => "Carrier Phase Shift Modulation (CPSM)",
            Self::Satcom => "SATCOM",
        }
    }
}


impl Marshal for TransmitterMajorModulation {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TransmitterMajorModulation {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for TransmitterMajorModulation {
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
        let original = TransmitterMajorModulation::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TransmitterMajorModulation::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TransmitterMajorModulation::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TransmitterMajorModulation::NoStatement);
    }
}
