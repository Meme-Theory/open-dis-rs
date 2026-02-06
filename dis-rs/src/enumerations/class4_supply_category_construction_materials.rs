use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Class 4 Supply Category - Construction Materials [UID 604] (SISO-REF-010 uid 604)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Class4SupplyCategoryConstructionMaterials {
    #[default]
    Other = 1,
    AConstruction = 2,
    BBarrier = 3,
}

impl Class4SupplyCategoryConstructionMaterials {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Other),
            2 => Some(Self::AConstruction),
            3 => Some(Self::BBarrier),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::AConstruction => "A - Construction",
            Self::BBarrier => "B - Barrier",
        }
    }
}


impl Marshal for Class4SupplyCategoryConstructionMaterials {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Class4SupplyCategoryConstructionMaterials {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for Class4SupplyCategoryConstructionMaterials {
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
        let original = Class4SupplyCategoryConstructionMaterials::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = Class4SupplyCategoryConstructionMaterials::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Class4SupplyCategoryConstructionMaterials::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Class4SupplyCategoryConstructionMaterials::Other);
    }
}
