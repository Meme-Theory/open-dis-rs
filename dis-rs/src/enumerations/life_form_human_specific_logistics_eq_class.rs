use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Logistics EQ Class [UID 525] (SISO-REF-010 uid 525)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificLogisticsEqClass {
    #[default]
    SlingLoadPendant = 1,
}

impl LifeFormHumanSpecificLogisticsEqClass {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::SlingLoadPendant),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SlingLoadPendant => "Sling Load Pendant",
        }
    }
}


impl Marshal for LifeFormHumanSpecificLogisticsEqClass {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificLogisticsEqClass {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::SlingLoadPendant))
    }
}

impl PduSize for LifeFormHumanSpecificLogisticsEqClass {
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
        let original = LifeFormHumanSpecificLogisticsEqClass::SlingLoadPendant;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = LifeFormHumanSpecificLogisticsEqClass::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificLogisticsEqClass::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificLogisticsEqClass::SlingLoadPendant);
    }
}
