use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Gridded Data-Data Representation [UID 247] (SISO-REF-010 uid 247)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum GriddedDataDataRepresentation {
    #[default]
    Type0 = 0,
    Type1 = 1,
    Type2 = 2,
}

impl GriddedDataDataRepresentation {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Type0),
            1 => Some(Self::Type1),
            2 => Some(Self::Type2),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Type0 => "Type 0",
            Self::Type1 => "Type 1",
            Self::Type2 => "Type 2",
        }
    }
}


impl Marshal for GriddedDataDataRepresentation {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for GriddedDataDataRepresentation {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Type0))
    }
}

impl PduSize for GriddedDataDataRepresentation {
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
        let original = GriddedDataDataRepresentation::Type0;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = GriddedDataDataRepresentation::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = GriddedDataDataRepresentation::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, GriddedDataDataRepresentation::Type0);
    }
}
