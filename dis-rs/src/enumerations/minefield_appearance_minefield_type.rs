use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Minefield Appearance-Minefield Type [UID 418] (SISO-REF-010 uid 418)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MinefieldAppearanceMinefieldType {
    #[default]
    MixedAntiPersonnelAndAntiTankMinefield = 0,
    PureAntiPersonnelMinefield = 1,
    PureAntiTankMinefield = 2,
}

impl MinefieldAppearanceMinefieldType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::MixedAntiPersonnelAndAntiTankMinefield),
            1 => Some(Self::PureAntiPersonnelMinefield),
            2 => Some(Self::PureAntiTankMinefield),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::MixedAntiPersonnelAndAntiTankMinefield => "Mixed Anti-Personnel and Anti-Tank Minefield",
            Self::PureAntiPersonnelMinefield => "Pure Anti-Personnel Minefield",
            Self::PureAntiTankMinefield => "Pure Anti-Tank Minefield",
        }
    }
}


impl Marshal for MinefieldAppearanceMinefieldType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for MinefieldAppearanceMinefieldType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::MixedAntiPersonnelAndAntiTankMinefield))
    }
}

impl PduSize for MinefieldAppearanceMinefieldType {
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
        let original = MinefieldAppearanceMinefieldType::MixedAntiPersonnelAndAntiTankMinefield;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = MinefieldAppearanceMinefieldType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = MinefieldAppearanceMinefieldType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, MinefieldAppearanceMinefieldType::MixedAntiPersonnelAndAntiTankMinefield);
    }
}
