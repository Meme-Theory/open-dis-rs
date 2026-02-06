use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Channel Detail [UID 152] (SISO-REF-010 uid 152)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ChannelDetail {
    #[default]
    None = 0,
    TraditionalAnalog = 1,
    VoIp = 2,
    Cellular = 3,
    Ethernet = 4,
    WiFi = 5,
}

impl ChannelDetail {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::TraditionalAnalog),
            2 => Some(Self::VoIp),
            3 => Some(Self::Cellular),
            4 => Some(Self::Ethernet),
            5 => Some(Self::WiFi),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::TraditionalAnalog => "Traditional Analog (POTS)",
            Self::VoIp => "VoIP",
            Self::Cellular => "Cellular",
            Self::Ethernet => "Ethernet",
            Self::WiFi => "WiFi",
        }
    }
}


impl Marshal for ChannelDetail {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ChannelDetail {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for ChannelDetail {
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
        let original = ChannelDetail::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ChannelDetail::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ChannelDetail::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ChannelDetail::None);
    }
}
