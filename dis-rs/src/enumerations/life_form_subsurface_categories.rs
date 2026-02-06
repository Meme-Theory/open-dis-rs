use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form Subsurface Categories [UID 479] (SISO-REF-010 uid 479)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormSubsurfaceCategories {
    #[default]
    Fish = 200,
    Mammal = 201,
    Mollusk = 202,
    Crustacean = 203,
    Insect = 204,
}

impl LifeFormSubsurfaceCategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            200 => Some(Self::Fish),
            201 => Some(Self::Mammal),
            202 => Some(Self::Mollusk),
            203 => Some(Self::Crustacean),
            204 => Some(Self::Insect),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Fish => "Fish",
            Self::Mammal => "Mammal",
            Self::Mollusk => "Mollusk",
            Self::Crustacean => "Crustacean",
            Self::Insect => "Insect",
        }
    }
}


impl Marshal for LifeFormSubsurfaceCategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormSubsurfaceCategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Fish))
    }
}

impl PduSize for LifeFormSubsurfaceCategories {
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
        let original = LifeFormSubsurfaceCategories::Fish;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [200]);
        let decoded = LifeFormSubsurfaceCategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormSubsurfaceCategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormSubsurfaceCategories::Fish);
    }
}
