use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Operating System Type [UID 691] (SISO-REF-010 uid 691)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberOperatingSystemType {
    #[default]
    MicrosoftDos = 1,
    MicrosoftWindows = 2,
    AppleMacOs = 3,
    DecVms = 4,
    IbmOs2 = 5,
    Android = 6,
    AppleIOs = 7,
    CiscoIos = 8,
    Firmware = 9,
    UnixLinux = 10,
}

impl CyberOperatingSystemType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::MicrosoftDos),
            2 => Some(Self::MicrosoftWindows),
            3 => Some(Self::AppleMacOs),
            4 => Some(Self::DecVms),
            5 => Some(Self::IbmOs2),
            6 => Some(Self::Android),
            7 => Some(Self::AppleIOs),
            8 => Some(Self::CiscoIos),
            9 => Some(Self::Firmware),
            10 => Some(Self::UnixLinux),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::MicrosoftDos => "Microsoft DOS",
            Self::MicrosoftWindows => "Microsoft Windows",
            Self::AppleMacOs => "Apple Mac OS",
            Self::DecVms => "DEC VMS",
            Self::IbmOs2 => "IBM OS_2",
            Self::Android => "Android",
            Self::AppleIOs => "Apple iOS",
            Self::CiscoIos => "Cisco IOS",
            Self::Firmware => "Firmware",
            Self::UnixLinux => "UNIX - Linux",
        }
    }
}


impl Marshal for CyberOperatingSystemType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberOperatingSystemType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::MicrosoftDos))
    }
}

impl PduSize for CyberOperatingSystemType {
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
        let original = CyberOperatingSystemType::MicrosoftDos;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberOperatingSystemType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberOperatingSystemType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberOperatingSystemType::MicrosoftDos);
    }
}
