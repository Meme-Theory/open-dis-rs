use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Hardware Degrade Type [UID 686] (SISO-REF-010 uid 686)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberHardwareDegradeType {
    #[default]
    Keyboard = 1,
    Mouse = 2,
    Display = 3,
    Sound = 4,
    KernelPanic = 5,
    RandomText = 6,
    Reboot = 7,
}

impl CyberHardwareDegradeType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Keyboard),
            2 => Some(Self::Mouse),
            3 => Some(Self::Display),
            4 => Some(Self::Sound),
            5 => Some(Self::KernelPanic),
            6 => Some(Self::RandomText),
            7 => Some(Self::Reboot),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Keyboard => "Keyboard",
            Self::Mouse => "Mouse",
            Self::Display => "Display",
            Self::Sound => "Sound",
            Self::KernelPanic => "Kernel Panic",
            Self::RandomText => "Random Text",
            Self::Reboot => "Reboot",
        }
    }
}


impl Marshal for CyberHardwareDegradeType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberHardwareDegradeType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Keyboard))
    }
}

impl PduSize for CyberHardwareDegradeType {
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
        let original = CyberHardwareDegradeType::Keyboard;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberHardwareDegradeType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberHardwareDegradeType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberHardwareDegradeType::Keyboard);
    }
}
