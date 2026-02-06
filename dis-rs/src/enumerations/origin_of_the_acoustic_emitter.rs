use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Origin of the Acoustic Emitter [UID 899] (SISO-REF-010 uid 899)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum OriginOfTheAcousticEmitter {
    #[default]
    Other = 0,
    Underwater = 1,
    Land = 2,
    Air = 3,
}

impl OriginOfTheAcousticEmitter {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Underwater),
            2 => Some(Self::Land),
            3 => Some(Self::Air),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Underwater => "Underwater",
            Self::Land => "Land",
            Self::Air => "Air",
        }
    }
}


impl Marshal for OriginOfTheAcousticEmitter {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for OriginOfTheAcousticEmitter {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for OriginOfTheAcousticEmitter {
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
        let original = OriginOfTheAcousticEmitter::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = OriginOfTheAcousticEmitter::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = OriginOfTheAcousticEmitter::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, OriginOfTheAcousticEmitter::Other);
    }
}
