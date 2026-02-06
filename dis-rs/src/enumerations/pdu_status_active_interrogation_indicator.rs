use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// DIS-PDU Status-Active Interrogation Indicator (AII) [UID 389] (SISO-REF-010 uid 389)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PduStatusActiveInterrogationIndicator {
    #[default]
    NotActive = 0,
    Active = 1,
}

impl PduStatusActiveInterrogationIndicator {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotActive),
            1 => Some(Self::Active),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotActive => "Not Active",
            Self::Active => "Active",
        }
    }
}


impl Marshal for PduStatusActiveInterrogationIndicator {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PduStatusActiveInterrogationIndicator {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotActive))
    }
}

impl PduSize for PduStatusActiveInterrogationIndicator {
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
        let original = PduStatusActiveInterrogationIndicator::NotActive;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PduStatusActiveInterrogationIndicator::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PduStatusActiveInterrogationIndicator::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PduStatusActiveInterrogationIndicator::NotActive);
    }
}
