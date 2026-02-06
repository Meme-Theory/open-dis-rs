use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Entity Clamping Type [UID 52] (SISO-REF-010 uid 52)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EntityClampingType {
    #[default]
    SystemDefault = 0,
    ConformalClamp = 1,
    NonConformalClamp = 2,
    ExtensionRecordDefinedClamp = 3,
}

impl EntityClampingType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::SystemDefault),
            1 => Some(Self::ConformalClamp),
            2 => Some(Self::NonConformalClamp),
            3 => Some(Self::ExtensionRecordDefinedClamp),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SystemDefault => "System Default",
            Self::ConformalClamp => "Conformal Clamp",
            Self::NonConformalClamp => "Non-Conformal Clamp",
            Self::ExtensionRecordDefinedClamp => "Extension record defined clamp",
        }
    }
}


impl Marshal for EntityClampingType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EntityClampingType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::SystemDefault))
    }
}

impl PduSize for EntityClampingType {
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
        let original = EntityClampingType::SystemDefault;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EntityClampingType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EntityClampingType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EntityClampingType::SystemDefault);
    }
}
