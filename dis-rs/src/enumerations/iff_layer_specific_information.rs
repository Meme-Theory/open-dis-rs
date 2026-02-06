use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IFF-Layer Specific Information [UID 87] (SISO-REF-010 uid 87)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IffLayerSpecificInformation {
    #[default]
    NoLayerSpecificInformationIsPresent = 0,
}

impl IffLayerSpecificInformation {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoLayerSpecificInformationIsPresent),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoLayerSpecificInformationIsPresent => "No Layer-Specific Information Is Present",
        }
    }
}


impl Marshal for IffLayerSpecificInformation {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IffLayerSpecificInformation {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoLayerSpecificInformationIsPresent))
    }
}

impl PduSize for IffLayerSpecificInformation {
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
        let original = IffLayerSpecificInformation::NoLayerSpecificInformationIsPresent;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IffLayerSpecificInformation::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IffLayerSpecificInformation::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IffLayerSpecificInformation::NoLayerSpecificInformationIsPresent);
    }
}
