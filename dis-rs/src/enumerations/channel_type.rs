use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Channel Type [UID 151] (SISO-REF-010 uid 151)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ChannelType {
    #[default]
    NotSpecified = 0,
    GenericIntercom = 1,
    VoiceTelephone = 2,
    InternetProtocolNetwork = 3,
}

impl ChannelType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotSpecified),
            1 => Some(Self::GenericIntercom),
            2 => Some(Self::VoiceTelephone),
            3 => Some(Self::InternetProtocolNetwork),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotSpecified => "Not Specified",
            Self::GenericIntercom => "Generic Intercom",
            Self::VoiceTelephone => "Voice Telephone",
            Self::InternetProtocolNetwork => "Internet Protocol Network",
        }
    }
}


impl Marshal for ChannelType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ChannelType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotSpecified))
    }
}

impl PduSize for ChannelType {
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
        let original = ChannelType::NotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ChannelType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ChannelType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ChannelType::NotSpecified);
    }
}
