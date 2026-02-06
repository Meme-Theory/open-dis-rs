use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Data Link Protocol Type [UID 680] (SISO-REF-010 uid 680)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberDataLinkProtocolType {
    #[default]
    Ethernet = 1,
    Wifi = 2,
    Atm = 3,
    LocalTalk = 4,
    Ppp = 5,
    TokenRing = 6,
    Vlan = 7,
    Bluetooth = 8,
    _1553bus = 9,
    Llc = 10,
}

impl CyberDataLinkProtocolType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Ethernet),
            2 => Some(Self::Wifi),
            3 => Some(Self::Atm),
            4 => Some(Self::LocalTalk),
            5 => Some(Self::Ppp),
            6 => Some(Self::TokenRing),
            7 => Some(Self::Vlan),
            8 => Some(Self::Bluetooth),
            9 => Some(Self::_1553bus),
            10 => Some(Self::Llc),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Ethernet => "Ethernet",
            Self::Wifi => "Wifi",
            Self::Atm => "ATM",
            Self::LocalTalk => "LocalTalk",
            Self::Ppp => "PPP",
            Self::TokenRing => "Token Ring",
            Self::Vlan => "VLAN",
            Self::Bluetooth => "Bluetooth",
            Self::_1553bus => "1553Bus",
            Self::Llc => "LLC",
        }
    }
}


impl Marshal for CyberDataLinkProtocolType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberDataLinkProtocolType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Ethernet))
    }
}

impl PduSize for CyberDataLinkProtocolType {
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
        let original = CyberDataLinkProtocolType::Ethernet;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberDataLinkProtocolType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberDataLinkProtocolType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberDataLinkProtocolType::Ethernet);
    }
}
