use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-Object Specific-Breach State [UID 407] (SISO-REF-010 uid 407)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceObjectSpecificBreachState {
    #[default]
    NoBreaching = 0,
    Breached = 1,
    Cleared = 2,
}

impl AppearanceObjectSpecificBreachState {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoBreaching),
            1 => Some(Self::Breached),
            2 => Some(Self::Cleared),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoBreaching => "No Breaching",
            Self::Breached => "Breached",
            Self::Cleared => "Cleared",
        }
    }
}


impl Marshal for AppearanceObjectSpecificBreachState {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceObjectSpecificBreachState {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoBreaching))
    }
}

impl PduSize for AppearanceObjectSpecificBreachState {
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
        let original = AppearanceObjectSpecificBreachState::NoBreaching;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceObjectSpecificBreachState::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceObjectSpecificBreachState::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceObjectSpecificBreachState::NoBreaching);
    }
}
