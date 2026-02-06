use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-Object Specific-Chemical Type [UID 408] (SISO-REF-010 uid 408)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceObjectSpecificChemicalType {
    #[default]
    Other = 0,
    Hydrochloric = 1,
    WhitePhosphorous = 2,
    RedPhosphorous = 3,
}

impl AppearanceObjectSpecificChemicalType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Hydrochloric),
            2 => Some(Self::WhitePhosphorous),
            3 => Some(Self::RedPhosphorous),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Hydrochloric => "Hydrochloric",
            Self::WhitePhosphorous => "White Phosphorous",
            Self::RedPhosphorous => "Red Phosphorous",
        }
    }
}


impl Marshal for AppearanceObjectSpecificChemicalType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceObjectSpecificChemicalType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for AppearanceObjectSpecificChemicalType {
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
        let original = AppearanceObjectSpecificChemicalType::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceObjectSpecificChemicalType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceObjectSpecificChemicalType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceObjectSpecificChemicalType::Other);
    }
}
