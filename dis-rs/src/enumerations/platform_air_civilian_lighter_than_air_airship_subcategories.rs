use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Air Civilian Lighter than Air, Airship Subcategories [UID 280] (SISO-REF-010 uid 280)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformAirCivilianLighterThanAirAirshipSubcategories {
    #[default]
    NonRigid = 1,
    SemiRigid = 2,
    Rigid = 3,
    Hybrid = 4,
}

impl PlatformAirCivilianLighterThanAirAirshipSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::NonRigid),
            2 => Some(Self::SemiRigid),
            3 => Some(Self::Rigid),
            4 => Some(Self::Hybrid),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NonRigid => "Non-rigid (blimp)",
            Self::SemiRigid => "Semi-rigid",
            Self::Rigid => "Rigid",
            Self::Hybrid => "Hybrid",
        }
    }
}


impl Marshal for PlatformAirCivilianLighterThanAirAirshipSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformAirCivilianLighterThanAirAirshipSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NonRigid))
    }
}

impl PduSize for PlatformAirCivilianLighterThanAirAirshipSubcategories {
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
        let original = PlatformAirCivilianLighterThanAirAirshipSubcategories::NonRigid;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = PlatformAirCivilianLighterThanAirAirshipSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformAirCivilianLighterThanAirAirshipSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformAirCivilianLighterThanAirAirshipSubcategories::NonRigid);
    }
}
