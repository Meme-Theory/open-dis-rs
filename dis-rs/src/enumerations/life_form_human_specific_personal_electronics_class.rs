use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Personal Electronics Class [UID 526] (SISO-REF-010 uid 526)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificPersonalElectronicsClass {
    #[default]
    CellPhone = 1,
    RadioTelephonePack = 2,
    UavUasRemoteController = 3,
}

impl LifeFormHumanSpecificPersonalElectronicsClass {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::CellPhone),
            2 => Some(Self::RadioTelephonePack),
            3 => Some(Self::UavUasRemoteController),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::CellPhone => "Cell Phone",
            Self::RadioTelephonePack => "Radio/Telephone Pack",
            Self::UavUasRemoteController => "UAV/UAS Remote Controller",
        }
    }
}


impl Marshal for LifeFormHumanSpecificPersonalElectronicsClass {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificPersonalElectronicsClass {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::CellPhone))
    }
}

impl PduSize for LifeFormHumanSpecificPersonalElectronicsClass {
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
        let original = LifeFormHumanSpecificPersonalElectronicsClass::CellPhone;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = LifeFormHumanSpecificPersonalElectronicsClass::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificPersonalElectronicsClass::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificPersonalElectronicsClass::CellPhone);
    }
}
