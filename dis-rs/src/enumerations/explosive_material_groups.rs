use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Explosive Material Groups [UID 309] (SISO-REF-010 uid 309)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ExplosiveMaterialGroups {
    #[default]
    General = 0,
    LiquidAviationMissileFuels = 1,
    LiquidOtherFuels = 2,
    LiquidExplosiveMaterial = 3,
    Solid = 4,
    Gaseous = 5,
    DustMaterial = 6,
}

impl ExplosiveMaterialGroups {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::General),
            1 => Some(Self::LiquidAviationMissileFuels),
            2 => Some(Self::LiquidOtherFuels),
            3 => Some(Self::LiquidExplosiveMaterial),
            4 => Some(Self::Solid),
            5 => Some(Self::Gaseous),
            6 => Some(Self::DustMaterial),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::LiquidAviationMissileFuels => "Liquid - Aviation/Missile Fuels",
            Self::LiquidOtherFuels => "Liquid - Other Fuels",
            Self::LiquidExplosiveMaterial => "Liquid Explosive Material",
            Self::Solid => "Solid",
            Self::Gaseous => "Gaseous",
            Self::DustMaterial => "Dust Material",
        }
    }
}


impl Marshal for ExplosiveMaterialGroups {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ExplosiveMaterialGroups {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::General))
    }
}

impl PduSize for ExplosiveMaterialGroups {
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
        let original = ExplosiveMaterialGroups::General;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ExplosiveMaterialGroups::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ExplosiveMaterialGroups::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ExplosiveMaterialGroups::General);
    }
}
