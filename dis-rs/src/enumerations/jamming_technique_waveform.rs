use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Jamming Technique - Waveform [UID 721] (SISO-REF-010 uid 721)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum JammingTechniqueWaveform {
    #[default]
    WaveformNotSpecified = 0,
    Noise = 10,
    Pulse = 20,
    ContinuousWave = 30,
}

impl JammingTechniqueWaveform {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::WaveformNotSpecified),
            10 => Some(Self::Noise),
            20 => Some(Self::Pulse),
            30 => Some(Self::ContinuousWave),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::WaveformNotSpecified => "Waveform Not Specified",
            Self::Noise => "Noise",
            Self::Pulse => "Pulse",
            Self::ContinuousWave => "Continuous Wave",
        }
    }
}


impl Marshal for JammingTechniqueWaveform {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for JammingTechniqueWaveform {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::WaveformNotSpecified))
    }
}

impl PduSize for JammingTechniqueWaveform {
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
        let original = JammingTechniqueWaveform::WaveformNotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = JammingTechniqueWaveform::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = JammingTechniqueWaveform::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, JammingTechniqueWaveform::WaveformNotSpecified);
    }
}
