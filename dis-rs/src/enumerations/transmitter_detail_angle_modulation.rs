use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Transmitter-Detail-Angle modulation [UID 158] (SISO-REF-010 uid 158)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TransmitterDetailAngleModulation {
    #[default]
    Other = 0,
    Fm = 1,
    Fsk = 2,
    Pm = 3,
    Msk = 4,
}

impl TransmitterDetailAngleModulation {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Fm),
            2 => Some(Self::Fsk),
            3 => Some(Self::Pm),
            4 => Some(Self::Msk),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Fm => "FM (Frequency Modulation)",
            Self::Fsk => "FSK (Frequency Shift Keying)",
            Self::Pm => "PM (Phase Modulation)",
            Self::Msk => "MSK (Minimum Shift Keying)",
        }
    }
}


impl Marshal for TransmitterDetailAngleModulation {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TransmitterDetailAngleModulation {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for TransmitterDetailAngleModulation {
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
        let original = TransmitterDetailAngleModulation::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TransmitterDetailAngleModulation::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TransmitterDetailAngleModulation::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TransmitterDetailAngleModulation::Other);
    }
}
