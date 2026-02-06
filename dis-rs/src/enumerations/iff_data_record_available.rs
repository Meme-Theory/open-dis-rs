use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IFF Data Record Available [UID 360] (SISO-REF-010 uid 360)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IffDataRecordAvailable {
    #[default]
    ComputeLocally = 0,
    IffDataRecordAvailable = 1,
}

impl IffDataRecordAvailable {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::ComputeLocally),
            1 => Some(Self::IffDataRecordAvailable),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::ComputeLocally => "Compute Locally",
            Self::IffDataRecordAvailable => "IFF Data Record Available",
        }
    }
}


impl Marshal for IffDataRecordAvailable {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IffDataRecordAvailable {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::ComputeLocally))
    }
}

impl PduSize for IffDataRecordAvailable {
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
        let original = IffDataRecordAvailable::ComputeLocally;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IffDataRecordAvailable::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IffDataRecordAvailable::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IffDataRecordAvailable::ComputeLocally);
    }
}
