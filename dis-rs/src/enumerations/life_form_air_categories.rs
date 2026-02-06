use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form Air Categories [UID 478] (SISO-REF-010 uid 478)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormAirCategories {
    #[default]
    Bird = 200,
    Insect = 201,
    Mammal = 202,
}

impl LifeFormAirCategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            200 => Some(Self::Bird),
            201 => Some(Self::Insect),
            202 => Some(Self::Mammal),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Bird => "Bird",
            Self::Insect => "Insect",
            Self::Mammal => "Mammal",
        }
    }
}


impl Marshal for LifeFormAirCategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormAirCategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Bird))
    }
}

impl PduSize for LifeFormAirCategories {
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
        let original = LifeFormAirCategories::Bird;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [200]);
        let decoded = LifeFormAirCategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormAirCategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormAirCategories::Bird);
    }
}
