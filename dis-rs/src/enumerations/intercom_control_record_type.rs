use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Intercom Control-Record Type [UID 185] (SISO-REF-010 uid 185)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IntercomControlRecordType {
    #[default]
    SpecificDestinationRecord = 1,
    GroupDestinationRecord = 2,
    GroupAssignmentRecord = 3,
}

impl IntercomControlRecordType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::SpecificDestinationRecord),
            2 => Some(Self::GroupDestinationRecord),
            3 => Some(Self::GroupAssignmentRecord),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SpecificDestinationRecord => "Specific Destination record",
            Self::GroupDestinationRecord => "Group Destination record",
            Self::GroupAssignmentRecord => "Group Assignment record",
        }
    }
}


impl Marshal for IntercomControlRecordType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IntercomControlRecordType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::SpecificDestinationRecord))
    }
}

impl PduSize for IntercomControlRecordType {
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
        let original = IntercomControlRecordType::SpecificDestinationRecord;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = IntercomControlRecordType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IntercomControlRecordType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IntercomControlRecordType::SpecificDestinationRecord);
    }
}
