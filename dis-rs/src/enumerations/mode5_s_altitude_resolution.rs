use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Mode 5/S Altitude Resolution [UID 361] (SISO-REF-010 uid 361)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Mode5SAltitudeResolution {
    #[default]
    _100Foot = 0,
    _25Foot = 1,
}

impl Mode5SAltitudeResolution {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::_100Foot),
            1 => Some(Self::_25Foot),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::_100Foot => "100-foot",
            Self::_25Foot => "25-foot",
        }
    }
}


impl Marshal for Mode5SAltitudeResolution {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Mode5SAltitudeResolution {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::_100Foot))
    }
}

impl PduSize for Mode5SAltitudeResolution {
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
        let original = Mode5SAltitudeResolution::_100Foot;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Mode5SAltitudeResolution::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Mode5SAltitudeResolution::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Mode5SAltitudeResolution::_100Foot);
    }
}
