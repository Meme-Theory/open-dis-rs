use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// NET ID Record-Mode [UID 298] (SISO-REF-010 uid 298)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum NetIdRecordMode {
    #[default]
    AHaveQuickIOrHaveQuickIiCombat = 1,
    BSaturnCombat = 2,
    TTraining = 3,
}

impl NetIdRecordMode {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::AHaveQuickIOrHaveQuickIiCombat),
            2 => Some(Self::BSaturnCombat),
            3 => Some(Self::TTraining),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::AHaveQuickIOrHaveQuickIiCombat => "A - HAVE QUICK I or HAVE QUICK II COMBAT",
            Self::BSaturnCombat => "B - SATURN COMBAT",
            Self::TTraining => "T - TRAINING",
        }
    }
}


impl Marshal for NetIdRecordMode {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for NetIdRecordMode {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::AHaveQuickIOrHaveQuickIiCombat))
    }
}

impl PduSize for NetIdRecordMode {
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
        let original = NetIdRecordMode::AHaveQuickIOrHaveQuickIiCombat;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = NetIdRecordMode::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = NetIdRecordMode::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, NetIdRecordMode::AHaveQuickIOrHaveQuickIiCombat);
    }
}
