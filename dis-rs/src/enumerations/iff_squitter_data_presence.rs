use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IFF Squitter Data Presence [UID 895] (SISO-REF-010 uid 895)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IffSquitterDataPresence {
    #[default]
    SquitterReportNotActive = 0,
    RegenerativeSquitterExtensionRecordIncluded = 1,
    RelatedGicbExtensionRecordIncluded = 2,
    BothARegenerativeAndARelatedGicbExtensionRecordIncluded = 3,
}

impl IffSquitterDataPresence {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::SquitterReportNotActive),
            1 => Some(Self::RegenerativeSquitterExtensionRecordIncluded),
            2 => Some(Self::RelatedGicbExtensionRecordIncluded),
            3 => Some(Self::BothARegenerativeAndARelatedGicbExtensionRecordIncluded),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SquitterReportNotActive => "Squitter report not active",
            Self::RegenerativeSquitterExtensionRecordIncluded => "Regenerative squitter extension record included",
            Self::RelatedGicbExtensionRecordIncluded => "Related GICB extension record included",
            Self::BothARegenerativeAndARelatedGicbExtensionRecordIncluded => "Both a regenerative and a related GICB extension record included",
        }
    }
}


impl Marshal for IffSquitterDataPresence {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IffSquitterDataPresence {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::SquitterReportNotActive))
    }
}

impl PduSize for IffSquitterDataPresence {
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
        let original = IffSquitterDataPresence::SquitterReportNotActive;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IffSquitterDataPresence::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IffSquitterDataPresence::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IffSquitterDataPresence::SquitterReportNotActive);
    }
}
