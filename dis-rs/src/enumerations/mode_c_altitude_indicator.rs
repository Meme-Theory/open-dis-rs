use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Mode C Altitude Indicator [UID 340] (SISO-REF-010 uid 340)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ModeCAltitudeIndicator {
    #[default]
    PositiveAltitudeAboveMsl = 0,
    NegativeAltitudeBelowMslUseAlternateModeCAltitude = 1,
}

impl ModeCAltitudeIndicator {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::PositiveAltitudeAboveMsl),
            1 => Some(Self::NegativeAltitudeBelowMslUseAlternateModeCAltitude),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::PositiveAltitudeAboveMsl => "Positive Altitude Above MSL",
            Self::NegativeAltitudeBelowMslUseAlternateModeCAltitude => "Negative Altitude Below MSL/Use Alternate Mode C Altitude",
        }
    }
}


impl Marshal for ModeCAltitudeIndicator {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ModeCAltitudeIndicator {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::PositiveAltitudeAboveMsl))
    }
}

impl PduSize for ModeCAltitudeIndicator {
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
        let original = ModeCAltitudeIndicator::PositiveAltitudeAboveMsl;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ModeCAltitudeIndicator::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ModeCAltitudeIndicator::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ModeCAltitudeIndicator::PositiveAltitudeAboveMsl);
    }
}
