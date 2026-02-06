use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-Launcher/Operational [UID 383] (SISO-REF-010 uid 383)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceLauncherOperational {
    #[default]
    NotRaisedNotOperational = 0,
    RaisedOperational = 1,
}

impl AppearanceLauncherOperational {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotRaisedNotOperational),
            1 => Some(Self::RaisedOperational),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotRaisedNotOperational => "Not Raised/Not Operational",
            Self::RaisedOperational => "Raised/Operational",
        }
    }
}


impl Marshal for AppearanceLauncherOperational {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceLauncherOperational {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotRaisedNotOperational))
    }
}

impl PduSize for AppearanceLauncherOperational {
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
        let original = AppearanceLauncherOperational::NotRaisedNotOperational;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceLauncherOperational::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceLauncherOperational::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceLauncherOperational::NotRaisedNotOperational);
    }
}
