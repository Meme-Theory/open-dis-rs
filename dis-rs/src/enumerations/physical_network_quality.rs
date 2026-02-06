use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Physical Network Quality [UID 767] (SISO-REF-010 uid 767)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PhysicalNetworkQuality {
    #[default]
    NoStatement = 0,
    Perfect = 1,
    Better = 2,
    Ok = 3,
    Poor = 4,
    Bad = 5,
}

impl PhysicalNetworkQuality {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::Perfect),
            2 => Some(Self::Better),
            3 => Some(Self::Ok),
            4 => Some(Self::Poor),
            5 => Some(Self::Bad),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::Perfect => "Perfect (no loss)",
            Self::Better => "Better (85% effective)",
            Self::Ok => "OK (70% effective)",
            Self::Poor => "Poor (33% effective)",
            Self::Bad => "Bad (10% effective)",
        }
    }
}


impl Marshal for PhysicalNetworkQuality {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PhysicalNetworkQuality {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for PhysicalNetworkQuality {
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
        let original = PhysicalNetworkQuality::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PhysicalNetworkQuality::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PhysicalNetworkQuality::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PhysicalNetworkQuality::NoStatement);
    }
}
