use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Animal Companions [UID 531] (SISO-REF-010 uid 531)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificAnimalCompanions {
    #[default]
    Other = 0,
    MilitaryWorkingDog = 1,
    MilitaryWorkingDogMineDetection = 2,
    MilitaryWorkingDogDrugDetection = 3,
}

impl LifeFormHumanSpecificAnimalCompanions {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::MilitaryWorkingDog),
            2 => Some(Self::MilitaryWorkingDogMineDetection),
            3 => Some(Self::MilitaryWorkingDogDrugDetection),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::MilitaryWorkingDog => "Military Working Dog",
            Self::MilitaryWorkingDogMineDetection => "Military Working Dog, Mine Detection",
            Self::MilitaryWorkingDogDrugDetection => "Military Working Dog, Drug Detection",
        }
    }
}


impl Marshal for LifeFormHumanSpecificAnimalCompanions {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificAnimalCompanions {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificAnimalCompanions {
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
        let original = LifeFormHumanSpecificAnimalCompanions::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificAnimalCompanions::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificAnimalCompanions::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificAnimalCompanions::Other);
    }
}
