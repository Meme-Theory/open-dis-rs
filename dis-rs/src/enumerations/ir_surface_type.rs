use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IR Surface Type [UID 711] (SISO-REF-010 uid 711)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IrSurfaceType {
    #[default]
    NoStatement = 0,
    Mirror = 1,
    Metal = 2,
    CoatedPainted = 3,
    Glass = 4,
}

impl IrSurfaceType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Mirror),
            2 => Some(Self::Metal),
            3 => Some(Self::CoatedPainted),
            4 => Some(Self::Glass),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No statement",
            Self::Mirror => "Mirror",
            Self::Metal => "Metal",
            Self::CoatedPainted => "Coated/Painted",
            Self::Glass => "Glass",
        }
    }
}


impl Marshal for IrSurfaceType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IrSurfaceType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for IrSurfaceType {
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
        let original = IrSurfaceType::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IrSurfaceType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IrSurfaceType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IrSurfaceType::NoStatement);
    }
}
