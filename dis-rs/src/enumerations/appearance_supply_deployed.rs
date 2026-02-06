use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Appearance-Supply Deployed [UID 399] (SISO-REF-010 uid 399)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AppearanceSupplyDeployed {
    #[default]
    NotApplicable = 0,
    Stowed = 1,
    Deployed = 2,
    DeployedAndActive = 3,
}

impl AppearanceSupplyDeployed {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotApplicable),
            1 => Some(Self::Stowed),
            2 => Some(Self::Deployed),
            3 => Some(Self::DeployedAndActive),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotApplicable => "Not Applicable",
            Self::Stowed => "Stowed",
            Self::Deployed => "Deployed",
            Self::DeployedAndActive => "Deployed and Active",
        }
    }
}


impl Marshal for AppearanceSupplyDeployed {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for AppearanceSupplyDeployed {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotApplicable))
    }
}

impl PduSize for AppearanceSupplyDeployed {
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
        let original = AppearanceSupplyDeployed::NotApplicable;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = AppearanceSupplyDeployed::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = AppearanceSupplyDeployed::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, AppearanceSupplyDeployed::NotApplicable);
    }
}
