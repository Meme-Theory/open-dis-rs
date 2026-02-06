use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Damage Area [UID 889] (SISO-REF-010 uid 889)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DamageArea {
    #[default]
    DamageArea1 = 0,
    DamageArea2 = 1,
    DamageArea3 = 2,
    DamageArea4 = 3,
    DamageArea5 = 4,
    DamageArea6 = 5,
    DamageArea7 = 6,
    DamageArea8 = 7,
}

impl DamageArea {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::DamageArea1),
            1 => Some(Self::DamageArea2),
            2 => Some(Self::DamageArea3),
            3 => Some(Self::DamageArea4),
            4 => Some(Self::DamageArea5),
            5 => Some(Self::DamageArea6),
            6 => Some(Self::DamageArea7),
            7 => Some(Self::DamageArea8),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::DamageArea1 => "Damage Area 1 (default is Side 1 = Front Side) or Not Applicable if Damage Areas are not defined.",
            Self::DamageArea2 => "Damage Area 2 (default is Side 2 = Right Side)",
            Self::DamageArea3 => "Damage Area 3 (default is Side 3 = Back Side)",
            Self::DamageArea4 => "Damage Area 4 (default is Side 4 = Left Side)",
            Self::DamageArea5 => "Damage Area 5 (default is Corner 1 = Front Right Corner)",
            Self::DamageArea6 => "Damage Area 6 (default is Corner 2 = Back Right Corner)",
            Self::DamageArea7 => "Damage Area 7 (default is Corner 3 = Back Left Corner)",
            Self::DamageArea8 => "Damage Area 8 (default is Corner 4 = Front Left Corner)",
        }
    }
}


impl Marshal for DamageArea {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for DamageArea {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::DamageArea1))
    }
}

impl PduSize for DamageArea {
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
        let original = DamageArea::DamageArea1;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = DamageArea::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = DamageArea::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, DamageArea::DamageArea1);
    }
}
