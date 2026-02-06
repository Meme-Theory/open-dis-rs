use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Signal-Encoding Class [UID 270] (SISO-REF-010 uid 270)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SignalEncodingClass {
    #[default]
    EncodedAudio = 0,
    RawBinaryData = 1,
    ApplicationSpecificData = 2,
    DatabaseIndex = 3,
}

impl SignalEncodingClass {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::EncodedAudio),
            1 => Some(Self::RawBinaryData),
            2 => Some(Self::ApplicationSpecificData),
            3 => Some(Self::DatabaseIndex),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::EncodedAudio => "Encoded audio",
            Self::RawBinaryData => "Raw Binary Data",
            Self::ApplicationSpecificData => "Application-Specific Data",
            Self::DatabaseIndex => "Database index",
        }
    }
}


impl Marshal for SignalEncodingClass {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SignalEncodingClass {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::EncodedAudio))
    }
}

impl PduSize for SignalEncodingClass {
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
        let original = SignalEncodingClass::EncodedAudio;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SignalEncodingClass::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SignalEncodingClass::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SignalEncodingClass::EncodedAudio);
    }
}
