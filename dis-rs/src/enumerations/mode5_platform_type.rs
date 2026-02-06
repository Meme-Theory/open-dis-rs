use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Mode 5 Platform Type [UID 396] (SISO-REF-010 uid 396)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Mode5PlatformType {
    #[default]
    GroundVehicle = 0,
    AirVehicle = 1,
}

impl Mode5PlatformType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::GroundVehicle),
            1 => Some(Self::AirVehicle),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::GroundVehicle => "Ground Vehicle",
            Self::AirVehicle => "Air Vehicle",
        }
    }
}


impl Marshal for Mode5PlatformType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Mode5PlatformType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::GroundVehicle))
    }
}

impl PduSize for Mode5PlatformType {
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
        let original = Mode5PlatformType::GroundVehicle;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = Mode5PlatformType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Mode5PlatformType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Mode5PlatformType::GroundVehicle);
    }
}
