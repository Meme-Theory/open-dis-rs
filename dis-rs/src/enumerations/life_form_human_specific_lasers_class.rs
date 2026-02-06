use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Lasers Class [UID 527] (SISO-REF-010 uid 527)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificLasersClass {
    #[default]
    GenericLaserDesignator = 1,
    GenericLaserPointer = 2,
}

impl LifeFormHumanSpecificLasersClass {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::GenericLaserDesignator),
            2 => Some(Self::GenericLaserPointer),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::GenericLaserDesignator => "Generic Laser Designator",
            Self::GenericLaserPointer => "Generic Laser Pointer",
        }
    }
}


impl Marshal for LifeFormHumanSpecificLasersClass {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificLasersClass {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::GenericLaserDesignator))
    }
}

impl PduSize for LifeFormHumanSpecificLasersClass {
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
        let original = LifeFormHumanSpecificLasersClass::GenericLaserDesignator;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = LifeFormHumanSpecificLasersClass::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificLasersClass::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificLasersClass::GenericLaserDesignator);
    }
}
