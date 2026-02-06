use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Ankle Styles [UID 643] (SISO-REF-010 uid 643)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AnkleStyles {
    #[default]
    None = 0,
    Socks = 1,
    MetalAnklet = 2,
    AnkleCuffRestraints = 100,
    GpsMonitor = 101,
}

impl AnkleStyles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::Socks),
            2 => Some(Self::MetalAnklet),
            100 => Some(Self::AnkleCuffRestraints),
            101 => Some(Self::GpsMonitor),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Socks => "Socks",
            Self::MetalAnklet => "Metal anklet",
            Self::AnkleCuffRestraints => "Ankle cuff restraints",
            Self::GpsMonitor => "GPS Monitor",
        }
    }
}


impl Marshal for AnkleStyles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AnkleStyles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for AnkleStyles {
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
        let original = AnkleStyles::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AnkleStyles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AnkleStyles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AnkleStyles::None);
    }
}
