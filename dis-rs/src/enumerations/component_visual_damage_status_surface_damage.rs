use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Component Visual Damage Status-Surface Damage [UID 376] (SISO-REF-010 uid 376)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ComponentVisualDamageStatusSurfaceDamage {
    #[default]
    NormalAppearance = 0,
    LightCharring = 1,
    HeavyCharring = 2,
    OneOrMoreHolesBurnedCompletelyThroughSurface = 3,
}

impl ComponentVisualDamageStatusSurfaceDamage {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NormalAppearance),
            1 => Some(Self::LightCharring),
            2 => Some(Self::HeavyCharring),
            3 => Some(Self::OneOrMoreHolesBurnedCompletelyThroughSurface),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NormalAppearance => "Normal Appearance",
            Self::LightCharring => "Light Charring",
            Self::HeavyCharring => "Heavy Charring",
            Self::OneOrMoreHolesBurnedCompletelyThroughSurface => "One or More Holes Burned Completely through Surface",
        }
    }
}


impl Marshal for ComponentVisualDamageStatusSurfaceDamage {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ComponentVisualDamageStatusSurfaceDamage {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NormalAppearance))
    }
}

impl PduSize for ComponentVisualDamageStatusSurfaceDamage {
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
        let original = ComponentVisualDamageStatusSurfaceDamage::NormalAppearance;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ComponentVisualDamageStatusSurfaceDamage::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ComponentVisualDamageStatusSurfaceDamage::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ComponentVisualDamageStatusSurfaceDamage::NormalAppearance);
    }
}
