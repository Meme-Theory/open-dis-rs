use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Rocket Launchers [UID 528] (SISO-REF-010 uid 528)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificRocketLaunchers {
    #[default]
    _90mmEnforcer = 1,
}

impl LifeFormHumanSpecificRocketLaunchers {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::_90mmEnforcer),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::_90mmEnforcer => "90mm Enforcer",
        }
    }
}


impl Marshal for LifeFormHumanSpecificRocketLaunchers {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificRocketLaunchers {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::_90mmEnforcer))
    }
}

impl PduSize for LifeFormHumanSpecificRocketLaunchers {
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
        let original = LifeFormHumanSpecificRocketLaunchers::_90mmEnforcer;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = LifeFormHumanSpecificRocketLaunchers::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificRocketLaunchers::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificRocketLaunchers::_90mmEnforcer);
    }
}
