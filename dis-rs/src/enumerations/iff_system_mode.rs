use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IFF-System Mode [UID 84] (SISO-REF-010 uid 84)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IffSystemMode {
    #[default]
    NoStatement = 0,
    Off = 1,
    Standby = 2,
    Normal = 3,
    Emergency = 4,
    LowOrLowSensitivity = 5,
}

impl IffSystemMode {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Off),
            2 => Some(Self::Standby),
            3 => Some(Self::Normal),
            4 => Some(Self::Emergency),
            5 => Some(Self::LowOrLowSensitivity),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::Off => "Off",
            Self::Standby => "Standby",
            Self::Normal => "Normal",
            Self::Emergency => "Emergency",
            Self::LowOrLowSensitivity => "Low or Low Sensitivity",
        }
    }
}


impl Marshal for IffSystemMode {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IffSystemMode {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for IffSystemMode {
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
        let original = IffSystemMode::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IffSystemMode::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IffSystemMode::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IffSystemMode::NoStatement);
    }
}
