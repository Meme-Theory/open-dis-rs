use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cover/Shroud Status [UID 426] (SISO-REF-010 uid 426)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CoverShroudStatus {
    #[default]
    Closed = 0,
    Opening = 1,
    CoverShroudBlownDetached = 2,
    OpenAttached = 3,
}

impl CoverShroudStatus {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Closed),
            1 => Some(Self::Opening),
            2 => Some(Self::CoverShroudBlownDetached),
            3 => Some(Self::OpenAttached),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Closed => "Closed",
            Self::Opening => "Opening",
            Self::CoverShroudBlownDetached => "Cover/Shroud Blown/Detached",
            Self::OpenAttached => "Open/Attached",
        }
    }
}


impl Marshal for CoverShroudStatus {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CoverShroudStatus {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Closed))
    }
}

impl PduSize for CoverShroudStatus {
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
        let original = CoverShroudStatus::Closed;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = CoverShroudStatus::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CoverShroudStatus::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CoverShroudStatus::Closed);
    }
}
