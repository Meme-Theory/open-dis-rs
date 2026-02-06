use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Color Pattern [UID 614] (SISO-REF-010 uid 614)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ColorPattern {
    #[default]
    None = 0,
    JungleCamo = 1,
    WinterCamo = 2,
    DesertCamo = 3,
    UsWoodlandCamo = 4,
    MossyOakCamo = 5,
    RealTreeCamo = 6,
    UniversalCamo = 7,
    MultiCamo = 8,
    MarpatCamo = 9,
    SixColorDesertCamo = 10,
    OperationCamo = 11,
}

impl ColorPattern {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::JungleCamo),
            2 => Some(Self::WinterCamo),
            3 => Some(Self::DesertCamo),
            4 => Some(Self::UsWoodlandCamo),
            5 => Some(Self::MossyOakCamo),
            6 => Some(Self::RealTreeCamo),
            7 => Some(Self::UniversalCamo),
            8 => Some(Self::MultiCamo),
            9 => Some(Self::MarpatCamo),
            10 => Some(Self::SixColorDesertCamo),
            11 => Some(Self::OperationCamo),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::JungleCamo => "Jungle Camo",
            Self::WinterCamo => "Winter Camo",
            Self::DesertCamo => "Desert Camo",
            Self::UsWoodlandCamo => "US Woodland Camo",
            Self::MossyOakCamo => "Mossy Oak Camo",
            Self::RealTreeCamo => "Real Tree Camo",
            Self::UniversalCamo => "Universal Camo",
            Self::MultiCamo => "Multi Camo",
            Self::MarpatCamo => "MARPAT Camo",
            Self::SixColorDesertCamo => "Six Color Desert Camo",
            Self::OperationCamo => "Operation Camo (OCP)",
        }
    }
}


impl Marshal for ColorPattern {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ColorPattern {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for ColorPattern {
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
        let original = ColorPattern::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ColorPattern::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ColorPattern::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ColorPattern::None);
    }
}
