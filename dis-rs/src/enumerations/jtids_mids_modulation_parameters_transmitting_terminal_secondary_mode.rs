use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// JTIDS/MIDS Modulation Parameters-Transmitting Terminal Secondary Mode [UID 174] (SISO-REF-010 uid 174)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum JtidsMidsModulationParametersTransmittingTerminalSecondaryMode {
    #[default]
    None = 0,
    NetPositionReference = 1,
    PrimaryNavigationController = 2,
    SecondaryNavigationController = 3,
}

impl JtidsMidsModulationParametersTransmittingTerminalSecondaryMode {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::NetPositionReference),
            2 => Some(Self::PrimaryNavigationController),
            3 => Some(Self::SecondaryNavigationController),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::NetPositionReference => "Net Position Reference",
            Self::PrimaryNavigationController => "Primary Navigation Controller",
            Self::SecondaryNavigationController => "Secondary Navigation Controller",
        }
    }
}


impl Marshal for JtidsMidsModulationParametersTransmittingTerminalSecondaryMode {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for JtidsMidsModulationParametersTransmittingTerminalSecondaryMode {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for JtidsMidsModulationParametersTransmittingTerminalSecondaryMode {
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
        let original = JtidsMidsModulationParametersTransmittingTerminalSecondaryMode::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = JtidsMidsModulationParametersTransmittingTerminalSecondaryMode::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = JtidsMidsModulationParametersTransmittingTerminalSecondaryMode::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, JtidsMidsModulationParametersTransmittingTerminalSecondaryMode::None);
    }
}
