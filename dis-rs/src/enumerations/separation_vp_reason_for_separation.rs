use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Separation VP-Reason for Separation [UID 282] (SISO-REF-010 uid 282)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SeparationVpReasonForSeparation {
    #[default]
    NoStatement = 0,
    AttachedPartSeparation = 1,
    SubmunitionSeparation = 2,
}

impl SeparationVpReasonForSeparation {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::AttachedPartSeparation),
            2 => Some(Self::SubmunitionSeparation),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::AttachedPartSeparation => "Attached Part Separation",
            Self::SubmunitionSeparation => "Submunition Separation",
        }
    }
}


impl Marshal for SeparationVpReasonForSeparation {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SeparationVpReasonForSeparation {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for SeparationVpReasonForSeparation {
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
        let original = SeparationVpReasonForSeparation::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SeparationVpReasonForSeparation::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SeparationVpReasonForSeparation::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SeparationVpReasonForSeparation::NoStatement);
    }
}
