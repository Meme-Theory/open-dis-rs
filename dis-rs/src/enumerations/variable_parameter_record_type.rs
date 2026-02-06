use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Variable Parameter Record Type [UID 56] (SISO-REF-010 uid 56)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum VariableParameterRecordType {
    #[default]
    ArticulatedPart = 0,
    AttachedPart = 1,
    Separation = 2,
    EntityType = 3,
    EntityAssociation = 4,
}

impl VariableParameterRecordType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::ArticulatedPart),
            1 => Some(Self::AttachedPart),
            2 => Some(Self::Separation),
            3 => Some(Self::EntityType),
            4 => Some(Self::EntityAssociation),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::ArticulatedPart => "Articulated Part",
            Self::AttachedPart => "Attached Part",
            Self::Separation => "Separation",
            Self::EntityType => "Entity Type",
            Self::EntityAssociation => "Entity Association",
        }
    }
}


impl Marshal for VariableParameterRecordType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for VariableParameterRecordType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::ArticulatedPart))
    }
}

impl PduSize for VariableParameterRecordType {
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
        let original = VariableParameterRecordType::ArticulatedPart;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = VariableParameterRecordType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = VariableParameterRecordType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, VariableParameterRecordType::ArticulatedPart);
    }
}
