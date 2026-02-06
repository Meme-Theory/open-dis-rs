use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Network Protocol Type [UID 690] (SISO-REF-010 uid 690)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberNetworkProtocolType {
    #[default]
    InternetProtocol = 1,
    Nat = 2,
    Icmp = 3,
    Arp = 4,
    Rip = 5,
    Ospf = 6,
    IPsec = 7,
}

impl CyberNetworkProtocolType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::InternetProtocol),
            2 => Some(Self::Nat),
            3 => Some(Self::Icmp),
            4 => Some(Self::Arp),
            5 => Some(Self::Rip),
            6 => Some(Self::Ospf),
            7 => Some(Self::IPsec),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::InternetProtocol => "Internet Protocol",
            Self::Nat => "NAT",
            Self::Icmp => "ICMP",
            Self::Arp => "ARP",
            Self::Rip => "RIP",
            Self::Ospf => "OSPF",
            Self::IPsec => "IPsec",
        }
    }
}


impl Marshal for CyberNetworkProtocolType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberNetworkProtocolType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::InternetProtocol))
    }
}

impl PduSize for CyberNetworkProtocolType {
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
        let original = CyberNetworkProtocolType::InternetProtocol;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberNetworkProtocolType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberNetworkProtocolType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberNetworkProtocolType::InternetProtocol);
    }
}
