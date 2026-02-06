use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IFF Applicable Modes [UID 339] (SISO-REF-010 uid 339)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IffApplicableModes {
    #[default]
    NoApplicableModesData = 0,
    AllModes = 1,
}

impl IffApplicableModes {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoApplicableModesData),
            1 => Some(Self::AllModes),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoApplicableModesData => "No Applicable Modes Data",
            Self::AllModes => "All Modes",
        }
    }
}


impl Marshal for IffApplicableModes {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IffApplicableModes {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoApplicableModesData))
    }
}

impl PduSize for IffApplicableModes {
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
        let original = IffApplicableModes::NoApplicableModesData;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IffApplicableModes::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IffApplicableModes::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IffApplicableModes::NoApplicableModesData);
    }
}
