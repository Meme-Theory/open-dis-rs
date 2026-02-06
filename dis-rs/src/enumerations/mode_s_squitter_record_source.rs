use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Mode S Squitter Record Source [UID 355] (SISO-REF-010 uid 355)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ModeSSquitterRecordSource {
    #[default]
    Layer4IffDataRecords = 0,
    Layer5GicbIffDataRecords = 1,
}

impl ModeSSquitterRecordSource {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Layer4IffDataRecords),
            1 => Some(Self::Layer5GicbIffDataRecords),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Layer4IffDataRecords => "Layer 4 IFF Data Records",
            Self::Layer5GicbIffDataRecords => "Layer 5 GICB IFF Data Records",
        }
    }
}


impl Marshal for ModeSSquitterRecordSource {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ModeSSquitterRecordSource {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Layer4IffDataRecords))
    }
}

impl PduSize for ModeSSquitterRecordSource {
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
        let original = ModeSSquitterRecordSource::Layer4IffDataRecords;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ModeSSquitterRecordSource::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ModeSSquitterRecordSource::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ModeSSquitterRecordSource::Layer4IffDataRecords);
    }
}
