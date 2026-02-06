use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Component Visual Damage Status-Smoke [UID 375] (SISO-REF-010 uid 375)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ComponentVisualDamageStatusSmoke {
    #[default]
    NoSmoke = 0,
    LightSmoke = 1,
    ModerateSmoke = 2,
    HeavySmoke = 3,
}

impl ComponentVisualDamageStatusSmoke {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoSmoke),
            1 => Some(Self::LightSmoke),
            2 => Some(Self::ModerateSmoke),
            3 => Some(Self::HeavySmoke),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoSmoke => "No Smoke",
            Self::LightSmoke => "Light Smoke",
            Self::ModerateSmoke => "Moderate Smoke",
            Self::HeavySmoke => "Heavy Smoke",
        }
    }
}


impl Marshal for ComponentVisualDamageStatusSmoke {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ComponentVisualDamageStatusSmoke {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoSmoke))
    }
}

impl PduSize for ComponentVisualDamageStatusSmoke {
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
        let original = ComponentVisualDamageStatusSmoke::NoSmoke;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ComponentVisualDamageStatusSmoke::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ComponentVisualDamageStatusSmoke::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ComponentVisualDamageStatusSmoke::NoSmoke);
    }
}
