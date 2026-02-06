use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Transmitter-Crypto System [UID 166] (SISO-REF-010 uid 166)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TransmitterCryptoSystem {
    #[default]
    NoEncryptionDevice = 0,
    Ky28 = 1,
    Ky58 = 2,
    NarrowSpectrumSecureVoice = 3,
    WideSpectrumSecureVoice = 4,
    SincgarsIcom = 5,
    Ky75 = 6,
    Ky100 = 7,
    Ky57 = 8,
    Kyv5 = 9,
    Link11Kg40aP = 10,
    Link11bKg40aS = 11,
    Link11Kg40ar = 12,
    Kgv135a = 13,
    TacticalSecureVoice = 14,
}

impl TransmitterCryptoSystem {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoEncryptionDevice),
            1 => Some(Self::Ky28),
            2 => Some(Self::Ky58),
            3 => Some(Self::NarrowSpectrumSecureVoice),
            4 => Some(Self::WideSpectrumSecureVoice),
            5 => Some(Self::SincgarsIcom),
            6 => Some(Self::Ky75),
            7 => Some(Self::Ky100),
            8 => Some(Self::Ky57),
            9 => Some(Self::Kyv5),
            10 => Some(Self::Link11Kg40aP),
            11 => Some(Self::Link11bKg40aS),
            12 => Some(Self::Link11Kg40ar),
            13 => Some(Self::Kgv135a),
            14 => Some(Self::TacticalSecureVoice),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoEncryptionDevice => "No Encryption Device",
            Self::Ky28 => "KY-28",
            Self::Ky58 => "KY-58",
            Self::NarrowSpectrumSecureVoice => "Narrow Spectrum Secure Voice (NSVE)",
            Self::WideSpectrumSecureVoice => "Wide Spectrum Secure Voice (WSVE)",
            Self::SincgarsIcom => "SINCGARS ICOM",
            Self::Ky75 => "KY-75",
            Self::Ky100 => "KY-100",
            Self::Ky57 => "KY-57",
            Self::Kyv5 => "KYV-5",
            Self::Link11Kg40aP => "Link 11 KG-40A-P (NTDS)",
            Self::Link11bKg40aS => "Link 11B KG-40A-S",
            Self::Link11Kg40ar => "Link 11 KG-40AR",
            Self::Kgv135a => "KGV-135A",
            Self::TacticalSecureVoice => "Tactical Secure Voice (TSV)",
        }
    }
}


impl Marshal for TransmitterCryptoSystem {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TransmitterCryptoSystem {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoEncryptionDevice))
    }
}

impl PduSize for TransmitterCryptoSystem {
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
        let original = TransmitterCryptoSystem::NoEncryptionDevice;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TransmitterCryptoSystem::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TransmitterCryptoSystem::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TransmitterCryptoSystem::NoEncryptionDevice);
    }
}
