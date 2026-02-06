use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Link 11 Signal Waveform [UID 734] (SISO-REF-010 uid 734)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Link11SignalWaveform {
    #[default]
    NoStatementClewFormat = 0,
    ConventionalLinkElevenWaveform = 1,
    SingleToneLinkElevenWaveform = 2,
}

impl Link11SignalWaveform {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatementClewFormat),
            1 => Some(Self::ConventionalLinkElevenWaveform),
            2 => Some(Self::SingleToneLinkElevenWaveform),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatementClewFormat => "No Statement - CLEW Format",
            Self::ConventionalLinkElevenWaveform => "Conventional Link Eleven Waveform (CLEW)",
            Self::SingleToneLinkElevenWaveform => "Single Tone Link Eleven Waveform (SLEW)",
        }
    }
}


impl Marshal for Link11SignalWaveform {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Link11SignalWaveform {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatementClewFormat))
    }
}

impl PduSize for Link11SignalWaveform {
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
        let original = Link11SignalWaveform::NoStatementClewFormat;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Link11SignalWaveform::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Link11SignalWaveform::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Link11SignalWaveform::NoStatementClewFormat);
    }
}
