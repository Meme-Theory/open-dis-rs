use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Eyewear Styles [UID 648] (SISO-REF-010 uid 648)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EyewearStyles {
    #[default]
    None = 0,
    PlasticEyeglasses = 1,
    MetalEyeglasses = 2,
    PlasticEyeglassesTinted = 100,
    MetalEyeglassesTinted = 101,
}

impl EyewearStyles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::PlasticEyeglasses),
            2 => Some(Self::MetalEyeglasses),
            100 => Some(Self::PlasticEyeglassesTinted),
            101 => Some(Self::MetalEyeglassesTinted),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::PlasticEyeglasses => "Plastic eyeglasses",
            Self::MetalEyeglasses => "Metal eyeglasses",
            Self::PlasticEyeglassesTinted => "Plastic eyeglasses, tinted",
            Self::MetalEyeglassesTinted => "Metal eyeglasses, tinted",
        }
    }
}


impl Marshal for EyewearStyles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EyewearStyles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for EyewearStyles {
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
        let original = EyewearStyles::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EyewearStyles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EyewearStyles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EyewearStyles::None);
    }
}
