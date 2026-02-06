use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IO Effects Record-IO Effect [UID 292] (SISO-REF-010 uid 292)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IoEffectsRecordIoEffect {
    #[default]
    NoStatement = 0,
    Denial = 1,
    Degradation = 2,
    Disruption = 3,
    TerminateEffect = 255,
}

impl IoEffectsRecordIoEffect {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Denial),
            2 => Some(Self::Degradation),
            3 => Some(Self::Disruption),
            255 => Some(Self::TerminateEffect),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::Denial => "Denial",
            Self::Degradation => "Degradation",
            Self::Disruption => "Disruption",
            Self::TerminateEffect => "Terminate Effect",
        }
    }
}


impl Marshal for IoEffectsRecordIoEffect {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IoEffectsRecordIoEffect {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for IoEffectsRecordIoEffect {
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
        let original = IoEffectsRecordIoEffect::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IoEffectsRecordIoEffect::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[254u8]);
        let decoded = IoEffectsRecordIoEffect::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IoEffectsRecordIoEffect::NoStatement);
    }
}
