use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// UA-Additional Passive Activity Parameter Index [UID 150] (SISO-REF-010 uid 150)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum UaAdditionalPassiveActivityParameterIndex {
    #[default]
    Other = 0,
}

impl UaAdditionalPassiveActivityParameterIndex {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
        }
    }
}


impl Marshal for UaAdditionalPassiveActivityParameterIndex {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for UaAdditionalPassiveActivityParameterIndex {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for UaAdditionalPassiveActivityParameterIndex {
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
        let original = UaAdditionalPassiveActivityParameterIndex::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = UaAdditionalPassiveActivityParameterIndex::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = UaAdditionalPassiveActivityParameterIndex::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, UaAdditionalPassiveActivityParameterIndex::Other);
    }
}
