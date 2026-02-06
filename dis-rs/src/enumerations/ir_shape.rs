use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IR Shape [UID 712] (SISO-REF-010 uid 712)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IrShape {
    #[default]
    NoStatement = 0,
    IsotropicPointSource1Face = 1,
    Octahedron8Faces = 2,
    Icosahedron20Faces = 3,
    PentakisDodecahedron60Faces = 4,
}

impl IrShape {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::IsotropicPointSource1Face),
            2 => Some(Self::Octahedron8Faces),
            3 => Some(Self::Icosahedron20Faces),
            4 => Some(Self::PentakisDodecahedron60Faces),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No statement (Reserved)",
            Self::IsotropicPointSource1Face => "Isotropic/Point Source - 1 face",
            Self::Octahedron8Faces => "Octahedron - 8 faces",
            Self::Icosahedron20Faces => "Icosahedron - 20 faces",
            Self::PentakisDodecahedron60Faces => "Pentakis Dodecahedron - 60 faces",
        }
    }
}


impl Marshal for IrShape {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IrShape {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for IrShape {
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
        let original = IrShape::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IrShape::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IrShape::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IrShape::NoStatement);
    }
}
