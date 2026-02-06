use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-Concealed Position [UID 385] (SISO-REF-010 uid 385)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceConcealedPosition {
    #[default]
    NotConcealed = 0,
    PreparedConcealedPosition = 1,
}

impl AppearanceConcealedPosition {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotConcealed),
            1 => Some(Self::PreparedConcealedPosition),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotConcealed => "Not Concealed",
            Self::PreparedConcealedPosition => "Prepared Concealed Position",
        }
    }
}


impl Marshal for AppearanceConcealedPosition {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceConcealedPosition {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotConcealed))
    }
}

impl PduSize for AppearanceConcealedPosition {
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
        let original = AppearanceConcealedPosition::NotConcealed;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceConcealedPosition::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceConcealedPosition::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceConcealedPosition::NotConcealed);
    }
}
