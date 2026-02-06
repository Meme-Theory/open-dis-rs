use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Hardware Damage Type [UID 685] (SISO-REF-010 uid 685)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberHardwareDamageType {
    #[default]
    BootLoop = 1,
    PhysicalDestruction = 2,
    HardDriveErased = 3,
}

impl CyberHardwareDamageType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::BootLoop),
            2 => Some(Self::PhysicalDestruction),
            3 => Some(Self::HardDriveErased),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::BootLoop => "Boot Loop",
            Self::PhysicalDestruction => "Physical Destruction",
            Self::HardDriveErased => "Hard Drive Erased",
        }
    }
}


impl Marshal for CyberHardwareDamageType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberHardwareDamageType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::BootLoop))
    }
}

impl PduSize for CyberHardwareDamageType {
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
        let original = CyberHardwareDamageType::BootLoop;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberHardwareDamageType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberHardwareDamageType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberHardwareDamageType::BootLoop);
    }
}
