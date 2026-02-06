use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Sensor Type Source [UID 414] (SISO-REF-010 uid 414)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SensorTypeSource {
    #[default]
    OtherActiveSensors = 0,
    Electromagnetic = 1,
    PassiveSensors = 2,
    MinefieldSensors = 3,
    UnderwaterAcoustics = 4,
    Lasers = 5,
}

impl SensorTypeSource {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::OtherActiveSensors),
            1 => Some(Self::Electromagnetic),
            2 => Some(Self::PassiveSensors),
            3 => Some(Self::MinefieldSensors),
            4 => Some(Self::UnderwaterAcoustics),
            5 => Some(Self::Lasers),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::OtherActiveSensors => "Other Active Sensors",
            Self::Electromagnetic => "Electromagnetic",
            Self::PassiveSensors => "Passive Sensors",
            Self::MinefieldSensors => "Minefield Sensors",
            Self::UnderwaterAcoustics => "Underwater Acoustics",
            Self::Lasers => "Lasers",
        }
    }
}


impl Marshal for SensorTypeSource {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SensorTypeSource {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::OtherActiveSensors))
    }
}

impl PduSize for SensorTypeSource {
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
        let original = SensorTypeSource::OtherActiveSensors;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SensorTypeSource::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SensorTypeSource::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SensorTypeSource::OtherActiveSensors);
    }
}
