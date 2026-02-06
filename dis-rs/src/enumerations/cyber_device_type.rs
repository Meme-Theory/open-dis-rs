use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Device Type [UID 683] (SISO-REF-010 uid 683)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberDeviceType {
    #[default]
    Generic = 1,
    Networking = 2,
    ComputerNode = 3,
    PortableComputer = 4,
    Controller = 5,
    Storage = 6,
    Sensor = 7,
    Printer = 8,
    Scanner = 9,
    Communications = 10,
    Hmi = 11,
    Monitoring = 12,
    IoT = 13,
    Security = 14,
}

impl CyberDeviceType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Generic),
            2 => Some(Self::Networking),
            3 => Some(Self::ComputerNode),
            4 => Some(Self::PortableComputer),
            5 => Some(Self::Controller),
            6 => Some(Self::Storage),
            7 => Some(Self::Sensor),
            8 => Some(Self::Printer),
            9 => Some(Self::Scanner),
            10 => Some(Self::Communications),
            11 => Some(Self::Hmi),
            12 => Some(Self::Monitoring),
            13 => Some(Self::IoT),
            14 => Some(Self::Security),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Generic => "Generic",
            Self::Networking => "Networking",
            Self::ComputerNode => "Computer Node",
            Self::PortableComputer => "Portable Computer",
            Self::Controller => "Controller",
            Self::Storage => "Storage",
            Self::Sensor => "Sensor",
            Self::Printer => "Printer",
            Self::Scanner => "Scanner",
            Self::Communications => "Communications",
            Self::Hmi => "HMI",
            Self::Monitoring => "Monitoring",
            Self::IoT => "IoT",
            Self::Security => "Security",
        }
    }
}


impl Marshal for CyberDeviceType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberDeviceType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Generic))
    }
}

impl PduSize for CyberDeviceType {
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
        let original = CyberDeviceType::Generic;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberDeviceType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberDeviceType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberDeviceType::Generic);
    }
}
