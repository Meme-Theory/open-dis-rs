use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Aircraft ID Source [UID 801] (SISO-REF-010 uid 801)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AircraftIdSource {
    #[default]
    ModeSAircraftIdentificationFieldValue = 0,
    GicbIffDataRecordAvailable = 1,
}

impl AircraftIdSource {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::ModeSAircraftIdentificationFieldValue),
            1 => Some(Self::GicbIffDataRecordAvailable),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::ModeSAircraftIdentificationFieldValue => "Mode S Aircraft Identification Field Value",
            Self::GicbIffDataRecordAvailable => "GICB IFF Data Record Available",
        }
    }
}


impl Marshal for AircraftIdSource {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AircraftIdSource {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::ModeSAircraftIdentificationFieldValue))
    }
}

impl PduSize for AircraftIdSource {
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
        let original = AircraftIdSource::ModeSAircraftIdentificationFieldValue;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AircraftIdSource::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AircraftIdSource::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AircraftIdSource::ModeSAircraftIdentificationFieldValue);
    }
}
