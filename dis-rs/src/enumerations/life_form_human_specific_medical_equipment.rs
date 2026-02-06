use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Medical Equipment [UID 530] (SISO-REF-010 uid 530)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificMedicalEquipment {
    #[default]
    Other = 0,
    FieldMedicalKit = 1,
    SurgicalKit = 2,
    FirstAidKit = 3,
}

impl LifeFormHumanSpecificMedicalEquipment {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::FieldMedicalKit),
            2 => Some(Self::SurgicalKit),
            3 => Some(Self::FirstAidKit),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::FieldMedicalKit => "Field Medical Kit",
            Self::SurgicalKit => "Surgical Kit",
            Self::FirstAidKit => "First Aid Kit",
        }
    }
}


impl Marshal for LifeFormHumanSpecificMedicalEquipment {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificMedicalEquipment {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificMedicalEquipment {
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
        let original = LifeFormHumanSpecificMedicalEquipment::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificMedicalEquipment::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificMedicalEquipment::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificMedicalEquipment::Other);
    }
}
