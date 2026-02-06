use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Entity VP Record-Change Indicator [UID 320] (SISO-REF-010 uid 320)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EntityVpRecordChangeIndicator {
    #[default]
    InitialReportOrNoChangeSinceLastIssuance = 0,
    ChangeSinceLastIssuance = 1,
}

impl EntityVpRecordChangeIndicator {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::InitialReportOrNoChangeSinceLastIssuance),
            1 => Some(Self::ChangeSinceLastIssuance),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::InitialReportOrNoChangeSinceLastIssuance => "Initial Report or No Change Since Last Issuance",
            Self::ChangeSinceLastIssuance => "Change Since Last Issuance",
        }
    }
}


impl Marshal for EntityVpRecordChangeIndicator {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EntityVpRecordChangeIndicator {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::InitialReportOrNoChangeSinceLastIssuance))
    }
}

impl PduSize for EntityVpRecordChangeIndicator {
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
        let original = EntityVpRecordChangeIndicator::InitialReportOrNoChangeSinceLastIssuance;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EntityVpRecordChangeIndicator::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EntityVpRecordChangeIndicator::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EntityVpRecordChangeIndicator::InitialReportOrNoChangeSinceLastIssuance);
    }
}
