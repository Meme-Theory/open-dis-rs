use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Waist Styles [UID 644] (SISO-REF-010 uid 644)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum WaistStyles {
    #[default]
    None = 0,
    LeatherBelt = 1,
    ClothBelt = 2,
    FannyPack = 3,
    ChainRestraint = 100,
    TacticalBeltWHolsterRight = 101,
    TacticalBeltWHolsterLeft = 102,
}

impl WaistStyles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::LeatherBelt),
            2 => Some(Self::ClothBelt),
            3 => Some(Self::FannyPack),
            100 => Some(Self::ChainRestraint),
            101 => Some(Self::TacticalBeltWHolsterRight),
            102 => Some(Self::TacticalBeltWHolsterLeft),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::LeatherBelt => "Leather Belt",
            Self::ClothBelt => "Cloth Belt",
            Self::FannyPack => "Fanny Pack",
            Self::ChainRestraint => "Chain Restraint",
            Self::TacticalBeltWHolsterRight => "Tactical Belt w/ Holster Right",
            Self::TacticalBeltWHolsterLeft => "Tactical Belt w/ Holster Left",
        }
    }
}


impl Marshal for WaistStyles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for WaistStyles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for WaistStyles {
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
        let original = WaistStyles::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = WaistStyles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = WaistStyles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, WaistStyles::None);
    }
}
