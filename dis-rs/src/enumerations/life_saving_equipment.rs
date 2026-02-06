use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life-Saving Equipment [UID 633] (SISO-REF-010 uid 633)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeSavingEquipment {
    #[default]
    Lifeboat = 1,
    Liferaft = 2,
    MobBoat = 3,
    Lifebuoy = 4,
}

impl LifeSavingEquipment {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Lifeboat),
            2 => Some(Self::Liferaft),
            3 => Some(Self::MobBoat),
            4 => Some(Self::Lifebuoy),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Lifeboat => "Lifeboat",
            Self::Liferaft => "Liferaft",
            Self::MobBoat => "MOB Boat",
            Self::Lifebuoy => "Lifebuoy",
        }
    }
}


impl Marshal for LifeSavingEquipment {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeSavingEquipment {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Lifeboat))
    }
}

impl PduSize for LifeSavingEquipment {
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
        let original = LifeSavingEquipment::Lifeboat;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = LifeSavingEquipment::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeSavingEquipment::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeSavingEquipment::Lifeboat);
    }
}
