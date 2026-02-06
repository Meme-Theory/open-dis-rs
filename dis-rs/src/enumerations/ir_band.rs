use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IR Band [UID 710] (SISO-REF-010 uid 710)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IrBand {
    #[default]
    NotSpecified = 0,
    ShortWave = 1,
    MidWave = 2,
    LongWave = 3,
}

impl IrBand {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotSpecified),
            1 => Some(Self::ShortWave),
            2 => Some(Self::MidWave),
            3 => Some(Self::LongWave),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotSpecified => "Not Specified",
            Self::ShortWave => "Short Wave",
            Self::MidWave => "Mid Wave",
            Self::LongWave => "Long Wave",
        }
    }
}


impl Marshal for IrBand {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IrBand {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotSpecified))
    }
}

impl PduSize for IrBand {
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
        let original = IrBand::NotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IrBand::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IrBand::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IrBand::NotSpecified);
    }
}
