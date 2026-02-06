use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Physical Network Medium [UID 764] (SISO-REF-010 uid 764)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PhysicalNetworkMedium {
    #[default]
    NoStatement = 0,
    TerrestrialIpNetwork = 1,
    RfIpNetwork = 2,
    RfVoiceRadio = 3,
    Datalink = 4,
    PotsPhoneline = 5,
    DirectConnection = 6,
}

impl PhysicalNetworkMedium {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::TerrestrialIpNetwork),
            2 => Some(Self::RfIpNetwork),
            3 => Some(Self::RfVoiceRadio),
            4 => Some(Self::Datalink),
            5 => Some(Self::PotsPhoneline),
            6 => Some(Self::DirectConnection),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::TerrestrialIpNetwork => "Terrestrial IP Network",
            Self::RfIpNetwork => "RF IP Network",
            Self::RfVoiceRadio => "RF Voice Radio",
            Self::Datalink => "Datalink",
            Self::PotsPhoneline => "POTS Phoneline",
            Self::DirectConnection => "Direct Connection (wire/fiber)",
        }
    }
}


impl Marshal for PhysicalNetworkMedium {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PhysicalNetworkMedium {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for PhysicalNetworkMedium {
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
        let original = PhysicalNetworkMedium::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PhysicalNetworkMedium::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PhysicalNetworkMedium::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PhysicalNetworkMedium::NoStatement);
    }
}
