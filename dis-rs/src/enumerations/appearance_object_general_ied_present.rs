use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-Object General-IED Present [UID 411] (SISO-REF-010 uid 411)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceObjectGeneralIedPresent {
    #[default]
    None = 0,
    Visible = 1,
    PartiallyHidden = 2,
    CompletelyHidden = 3,
}

impl AppearanceObjectGeneralIedPresent {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::Visible),
            2 => Some(Self::PartiallyHidden),
            3 => Some(Self::CompletelyHidden),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Visible => "Visible",
            Self::PartiallyHidden => "Partially Hidden",
            Self::CompletelyHidden => "Completely Hidden",
        }
    }
}


impl Marshal for AppearanceObjectGeneralIedPresent {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceObjectGeneralIedPresent {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for AppearanceObjectGeneralIedPresent {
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
        let original = AppearanceObjectGeneralIedPresent::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceObjectGeneralIedPresent::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceObjectGeneralIedPresent::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceObjectGeneralIedPresent::None);
    }
}
