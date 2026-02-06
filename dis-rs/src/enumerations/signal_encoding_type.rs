use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Signal-Encoding Type [UID 271] (SISO-REF-010 uid 271)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SignalEncodingType {
    #[default]
    _8BitMuLaw = 1,
    Cvsd = 2,
    Adpcm = 3,
    _16BitLinearPcm2sComplementBigEndian = 4,
    _8BitLinearPcmUnsigned = 5,
    Vq = 6,
    UnavailableForUse = 7,
    GsmFullRate = 8,
    GsmHalfRate = 9,
    SpeexNarrowBand = 10,
    Opus = 11,
    Lpc10 = 12,
    _16BitLinearPcm2sComplementLittleEndian = 100,
    UnavailableForUse2 = 255,
}

impl SignalEncodingType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::_8BitMuLaw),
            2 => Some(Self::Cvsd),
            3 => Some(Self::Adpcm),
            4 => Some(Self::_16BitLinearPcm2sComplementBigEndian),
            5 => Some(Self::_8BitLinearPcmUnsigned),
            6 => Some(Self::Vq),
            7 => Some(Self::UnavailableForUse),
            8 => Some(Self::GsmFullRate),
            9 => Some(Self::GsmHalfRate),
            10 => Some(Self::SpeexNarrowBand),
            11 => Some(Self::Opus),
            12 => Some(Self::Lpc10),
            100 => Some(Self::_16BitLinearPcm2sComplementLittleEndian),
            255 => Some(Self::UnavailableForUse2),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::_8BitMuLaw => "8-bit mu-law (ITU-T G.711)",
            Self::Cvsd => "CVSD (MIL-STD-188-113)",
            Self::Adpcm => "ADPCM (ITU-T G.726)",
            Self::_16BitLinearPcm2sComplementBigEndian => "16-bit Linear PCM 2s Complement, Big Endian",
            Self::_8BitLinearPcmUnsigned => "8-bit Linear PCM, Unsigned",
            Self::Vq => "VQ (Vector Quantization)",
            Self::UnavailableForUse => "(unavailable for use)",
            Self::GsmFullRate => "GSM Full-Rate (ETSI 06.10)",
            Self::GsmHalfRate => "GSM Half-Rate (ETSI 06.20)",
            Self::SpeexNarrowBand => "Speex Narrow Band",
            Self::Opus => "Opus",
            Self::Lpc10 => "LPC-10 (FIPS PUB 137)",
            Self::_16BitLinearPcm2sComplementLittleEndian => "16-bit Linear PCM 2s Complement, Little Endian",
            Self::UnavailableForUse2 => "(unavailable for use)",
        }
    }
}


impl Marshal for SignalEncodingType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SignalEncodingType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::_8BitMuLaw))
    }
}

impl PduSize for SignalEncodingType {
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
        let original = SignalEncodingType::_8BitMuLaw;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = SignalEncodingType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[254u8]);
        let decoded = SignalEncodingType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SignalEncodingType::_8BitMuLaw);
    }
}
