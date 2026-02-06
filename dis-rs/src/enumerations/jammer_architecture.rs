use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Jammer Architecture [UID 718] (SISO-REF-010 uid 718)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum JammerArchitecture {
    #[default]
    None = 0,
    Other = 1,
    Transponder = 10,
    AnalogRepeater = 20,
    DigitalRadioFrequencyMemory = 30,
    DirectDigitalSynthesis = 40,
}

impl JammerArchitecture {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::Other),
            10 => Some(Self::Transponder),
            20 => Some(Self::AnalogRepeater),
            30 => Some(Self::DigitalRadioFrequencyMemory),
            40 => Some(Self::DirectDigitalSynthesis),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Other => "Other",
            Self::Transponder => "Transponder",
            Self::AnalogRepeater => "Analog Repeater",
            Self::DigitalRadioFrequencyMemory => "Digital Radio Frequency Memory (DRFM)",
            Self::DirectDigitalSynthesis => "Direct Digital Synthesis (DDS)",
        }
    }
}


impl Marshal for JammerArchitecture {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for JammerArchitecture {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for JammerArchitecture {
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
        let original = JammerArchitecture::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = JammerArchitecture::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = JammerArchitecture::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, JammerArchitecture::None);
    }
}
