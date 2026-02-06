use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Physical Layer Type [UID 693] (SISO-REF-010 uid 693)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberPhysicalLayerType {
    #[default]
    Wired = 1,
    Wireless = 2,
}

impl CyberPhysicalLayerType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Wired),
            2 => Some(Self::Wireless),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Wired => "Wired",
            Self::Wireless => "Wireless",
        }
    }
}


impl Marshal for CyberPhysicalLayerType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberPhysicalLayerType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Wired))
    }
}

impl PduSize for CyberPhysicalLayerType {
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
        let original = CyberPhysicalLayerType::Wired;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberPhysicalLayerType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberPhysicalLayerType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberPhysicalLayerType::Wired);
    }
}
