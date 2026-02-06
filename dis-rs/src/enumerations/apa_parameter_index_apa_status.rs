use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// APA Parameter Index-APA Status [UID 281] (SISO-REF-010 uid 281)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ApaParameterIndexApaStatus {
    #[default]
    DeselectedOff = 0,
    ApaValueChangeOnly = 1,
    StateChange = 2,
    RecordActivation = 3,
}

impl ApaParameterIndexApaStatus {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::DeselectedOff),
            1 => Some(Self::ApaValueChangeOnly),
            2 => Some(Self::StateChange),
            3 => Some(Self::RecordActivation),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::DeselectedOff => "Deselected/Off",
            Self::ApaValueChangeOnly => "APA Value Change Only",
            Self::StateChange => "State Change",
            Self::RecordActivation => "Record Activation",
        }
    }
}


impl Marshal for ApaParameterIndexApaStatus {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ApaParameterIndexApaStatus {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::DeselectedOff))
    }
}

impl PduSize for ApaParameterIndexApaStatus {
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
        let original = ApaParameterIndexApaStatus::DeselectedOff;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ApaParameterIndexApaStatus::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ApaParameterIndexApaStatus::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ApaParameterIndexApaStatus::DeselectedOff);
    }
}
