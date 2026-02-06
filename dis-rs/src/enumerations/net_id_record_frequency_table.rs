use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// NET ID Record-Frequency Table [UID 299] (SISO-REF-010 uid 299)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum NetIdRecordFrequencyTable {
    #[default]
    HqIOperations = 0,
    HqiiNatoEuropeAreaOperations = 1,
    HqiiNonNatoEuropeAreaOperations = 2,
    SaturnOperations = 3,
}

impl NetIdRecordFrequencyTable {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::HqIOperations),
            1 => Some(Self::HqiiNatoEuropeAreaOperations),
            2 => Some(Self::HqiiNonNatoEuropeAreaOperations),
            3 => Some(Self::SaturnOperations),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::HqIOperations => "HQ I Operations",
            Self::HqiiNatoEuropeAreaOperations => "HQII - NATO/Europe Area Operations",
            Self::HqiiNonNatoEuropeAreaOperations => "HQII - Non-NATO/Europe Area Operations",
            Self::SaturnOperations => "SATURN Operations",
        }
    }
}


impl Marshal for NetIdRecordFrequencyTable {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for NetIdRecordFrequencyTable {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::HqIOperations))
    }
}

impl PduSize for NetIdRecordFrequencyTable {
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
        let original = NetIdRecordFrequencyTable::HqIOperations;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = NetIdRecordFrequencyTable::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = NetIdRecordFrequencyTable::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, NetIdRecordFrequencyTable::HqIOperations);
    }
}
