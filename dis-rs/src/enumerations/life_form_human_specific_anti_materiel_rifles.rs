use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Anti-Materiel Rifles [UID 510] (SISO-REF-010 uid 510)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificAntiMaterielRifles {
    #[default]
    Other = 0,
    _127mmAw50 = 10,
    _127mmAw50f = 11,
    _127mmTasko7et3 = 12,
}

impl LifeFormHumanSpecificAntiMaterielRifles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            10 => Some(Self::_127mmAw50),
            11 => Some(Self::_127mmAw50f),
            12 => Some(Self::_127mmTasko7et3),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::_127mmAw50 => "12.7mm AW50",
            Self::_127mmAw50f => "12.7mm AW50F",
            Self::_127mmTasko7et3 => "12.7mm TASKO 7ET3",
        }
    }
}


impl Marshal for LifeFormHumanSpecificAntiMaterielRifles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificAntiMaterielRifles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificAntiMaterielRifles {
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
        let original = LifeFormHumanSpecificAntiMaterielRifles::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificAntiMaterielRifles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificAntiMaterielRifles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificAntiMaterielRifles::Other);
    }
}
