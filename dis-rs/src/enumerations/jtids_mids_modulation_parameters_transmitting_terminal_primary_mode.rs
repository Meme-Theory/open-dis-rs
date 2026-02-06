use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// JTIDS/MIDS Modulation Parameters-Transmitting Terminal Primary Mode [UID 173] (SISO-REF-010 uid 173)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum JtidsMidsModulationParametersTransmittingTerminalPrimaryMode {
    #[default]
    Ntr = 1,
    JtidsUnitParticipant = 2,
}

impl JtidsMidsModulationParametersTransmittingTerminalPrimaryMode {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Ntr),
            2 => Some(Self::JtidsUnitParticipant),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Ntr => "NTR",
            Self::JtidsUnitParticipant => "JTIDS Unit Participant",
        }
    }
}


impl Marshal for JtidsMidsModulationParametersTransmittingTerminalPrimaryMode {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for JtidsMidsModulationParametersTransmittingTerminalPrimaryMode {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Ntr))
    }
}

impl PduSize for JtidsMidsModulationParametersTransmittingTerminalPrimaryMode {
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
        let original = JtidsMidsModulationParametersTransmittingTerminalPrimaryMode::Ntr;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = JtidsMidsModulationParametersTransmittingTerminalPrimaryMode::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = JtidsMidsModulationParametersTransmittingTerminalPrimaryMode::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, JtidsMidsModulationParametersTransmittingTerminalPrimaryMode::Ntr);
    }
}
