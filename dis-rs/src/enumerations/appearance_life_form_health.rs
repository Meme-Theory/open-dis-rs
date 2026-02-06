use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-Life Form Health [UID 390] (SISO-REF-010 uid 390)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceLifeFormHealth {
    #[default]
    NoInjury = 0,
    SlightInjury = 1,
    ModerateInjury = 2,
    FatalInjury = 3,
}

impl AppearanceLifeFormHealth {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoInjury),
            1 => Some(Self::SlightInjury),
            2 => Some(Self::ModerateInjury),
            3 => Some(Self::FatalInjury),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoInjury => "No Injury",
            Self::SlightInjury => "Slight Injury",
            Self::ModerateInjury => "Moderate Injury",
            Self::FatalInjury => "Fatal Injury",
        }
    }
}


impl Marshal for AppearanceLifeFormHealth {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceLifeFormHealth {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoInjury))
    }
}

impl PduSize for AppearanceLifeFormHealth {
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
        let original = AppearanceLifeFormHealth::NoInjury;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceLifeFormHealth::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceLifeFormHealth::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceLifeFormHealth::NoInjury);
    }
}
