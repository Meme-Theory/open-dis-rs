use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Mortars [UID 512] (SISO-REF-010 uid 512)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificMortars {
    #[default]
    Others = 0,
    _60mmM224 = 30,
    _60mmAntos = 31,
    _60mmKba118 = 32,
    _60mmKba48m = 33,
    _60mmM6C640Mk1 = 34,
    _81mmF2 = 50,
    _81mmL16 = 51,
    _81mmM252 = 52,
    _81mmMx2Km = 53,
    _82mmUpik82 = 54,
    _120mmSoltamK6M120 = 60,
    _120mmM121 = 61,
    _120mmM12015Molot = 62,
}

impl LifeFormHumanSpecificMortars {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Others),
            30 => Some(Self::_60mmM224),
            31 => Some(Self::_60mmAntos),
            32 => Some(Self::_60mmKba118),
            33 => Some(Self::_60mmKba48m),
            34 => Some(Self::_60mmM6C640Mk1),
            50 => Some(Self::_81mmF2),
            51 => Some(Self::_81mmL16),
            52 => Some(Self::_81mmM252),
            53 => Some(Self::_81mmMx2Km),
            54 => Some(Self::_82mmUpik82),
            60 => Some(Self::_120mmSoltamK6M120),
            61 => Some(Self::_120mmM121),
            62 => Some(Self::_120mmM12015Molot),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Others => "Others",
            Self::_60mmM224 => "60mm M224",
            Self::_60mmAntos => "60mm ANTOS",
            Self::_60mmKba118 => "60mm KBA-118",
            Self::_60mmKba48m => "60mm KBA-48M",
            Self::_60mmM6C640Mk1 => "60mm M6 C-640 MK1",
            Self::_81mmF2 => "81mm F2",
            Self::_81mmL16 => "81mm L16",
            Self::_81mmM252 => "81mm M252",
            Self::_81mmMx2Km => "81mm MX2-KM",
            Self::_82mmUpik82 => "82mm UPIK-82",
            Self::_120mmSoltamK6M120 => "120mm Soltam K6/M120",
            Self::_120mmM121 => "120mm M121",
            Self::_120mmM12015Molot => "120mm M120-15 Molot",
        }
    }
}


impl Marshal for LifeFormHumanSpecificMortars {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificMortars {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Others))
    }
}

impl PduSize for LifeFormHumanSpecificMortars {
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
        let original = LifeFormHumanSpecificMortars::Others;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificMortars::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificMortars::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificMortars::Others);
    }
}
