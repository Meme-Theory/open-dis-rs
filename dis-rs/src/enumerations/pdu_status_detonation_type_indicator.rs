use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// DIS-PDU Status-Detonation Type Indicator (DTI) [UID 305] (SISO-REF-010 uid 305)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PduStatusDetonationTypeIndicator {
    #[default]
    Munition = 0,
    Expendable = 1,
    NonMunitionExplosion = 2,
}

impl PduStatusDetonationTypeIndicator {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Munition),
            1 => Some(Self::Expendable),
            2 => Some(Self::NonMunitionExplosion),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Munition => "Munition",
            Self::Expendable => "Expendable",
            Self::NonMunitionExplosion => "Non-munition Explosion",
        }
    }
}


impl Marshal for PduStatusDetonationTypeIndicator {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PduStatusDetonationTypeIndicator {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Munition))
    }
}

impl PduSize for PduStatusDetonationTypeIndicator {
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
        let original = PduStatusDetonationTypeIndicator::Munition;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PduStatusDetonationTypeIndicator::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PduStatusDetonationTypeIndicator::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PduStatusDetonationTypeIndicator::Munition);
    }
}
