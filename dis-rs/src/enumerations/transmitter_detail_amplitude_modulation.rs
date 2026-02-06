use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Transmitter-Detail-Amplitude Modulation [UID 156] (SISO-REF-010 uid 156)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TransmitterDetailAmplitudeModulation {
    #[default]
    Other = 0,
    Afsk = 1,
    Am = 2,
    Cw = 3,
    Dsb = 4,
    Isb = 5,
    Lsb = 6,
    SsbFull = 7,
    SsbReduc = 8,
    Usb = 9,
    Vsb = 10,
}

impl TransmitterDetailAmplitudeModulation {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Afsk),
            2 => Some(Self::Am),
            3 => Some(Self::Cw),
            4 => Some(Self::Dsb),
            5 => Some(Self::Isb),
            6 => Some(Self::Lsb),
            7 => Some(Self::SsbFull),
            8 => Some(Self::SsbReduc),
            9 => Some(Self::Usb),
            10 => Some(Self::Vsb),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Afsk => "AFSK (Audio Frequency Shift Keying)",
            Self::Am => "AM (Amplitude Modulation)",
            Self::Cw => "CW (Continuous Wave Modulation)",
            Self::Dsb => "DSB (Double Sideband)",
            Self::Isb => "ISB (Independent Sideband)",
            Self::Lsb => "LSB (Single Band Suppressed Carrier, Lower Sideband Mode)",
            Self::SsbFull => "SSB-Full (Single Sideband Full Carrier)",
            Self::SsbReduc => "SSB-Reduc (Single Band Reduced Carrier)",
            Self::Usb => "USB (Single Band Suppressed Carrier, Upper Sideband Mode)",
            Self::Vsb => "VSB (Vestigial Sideband)",
        }
    }
}


impl Marshal for TransmitterDetailAmplitudeModulation {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TransmitterDetailAmplitudeModulation {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for TransmitterDetailAmplitudeModulation {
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
        let original = TransmitterDetailAmplitudeModulation::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TransmitterDetailAmplitudeModulation::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TransmitterDetailAmplitudeModulation::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TransmitterDetailAmplitudeModulation::Other);
    }
}
