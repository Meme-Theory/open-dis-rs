use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Class 8 Supply Category - Medical Material [UID 608] (SISO-REF-010 uid 608)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Class8SupplyCategoryMedicalMaterial {
    #[default]
    Other = 1,
    AMedicalMateriel = 2,
    BBloodFluids = 3,
}

impl Class8SupplyCategoryMedicalMaterial {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Other),
            2 => Some(Self::AMedicalMateriel),
            3 => Some(Self::BBloodFluids),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::AMedicalMateriel => "A - Medical Materiel",
            Self::BBloodFluids => "B - Blood / Fluids",
        }
    }
}


impl Marshal for Class8SupplyCategoryMedicalMaterial {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Class8SupplyCategoryMedicalMaterial {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for Class8SupplyCategoryMedicalMaterial {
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
        let original = Class8SupplyCategoryMedicalMaterial::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = Class8SupplyCategoryMedicalMaterial::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Class8SupplyCategoryMedicalMaterial::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Class8SupplyCategoryMedicalMaterial::Other);
    }
}
