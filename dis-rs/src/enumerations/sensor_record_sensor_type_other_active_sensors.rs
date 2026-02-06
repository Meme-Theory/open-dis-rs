use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Sensor Record-Sensor Type-Other Active Sensors [UID 325] (SISO-REF-010 uid 325)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SensorRecordSensorTypeOtherActiveSensors {
    #[default]
    Undefined = 0,
}

impl SensorRecordSensorTypeOtherActiveSensors {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Undefined),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Undefined => "Undefined",
        }
    }
}


impl Marshal for SensorRecordSensorTypeOtherActiveSensors {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SensorRecordSensorTypeOtherActiveSensors {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Undefined))
    }
}

impl PduSize for SensorRecordSensorTypeOtherActiveSensors {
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
        let original = SensorRecordSensorTypeOtherActiveSensors::Undefined;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SensorRecordSensorTypeOtherActiveSensors::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SensorRecordSensorTypeOtherActiveSensors::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SensorRecordSensorTypeOtherActiveSensors::Undefined);
    }
}
