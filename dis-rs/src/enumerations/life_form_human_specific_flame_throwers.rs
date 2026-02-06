use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Flame Throwers [UID 523] (SISO-REF-010 uid 523)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificFlameThrowers {
    #[default]
    Other = 0,
    Handflammpatrone = 10,
    FmW41 = 11,
    M1a1 = 20,
    M2a17 = 21,
    M9a17 = 22,
    Lpo50 = 30,
    KPattern = 35,
    PortableNo2AckPack = 36,
    Marsden = 37,
    Harvey = 38,
    Roks2 = 45,
    Roks3 = 46,
    Type93 = 50,
    Type100 = 51,
}

impl LifeFormHumanSpecificFlameThrowers {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            10 => Some(Self::Handflammpatrone),
            11 => Some(Self::FmW41),
            20 => Some(Self::M1a1),
            21 => Some(Self::M2a17),
            22 => Some(Self::M9a17),
            30 => Some(Self::Lpo50),
            35 => Some(Self::KPattern),
            36 => Some(Self::PortableNo2AckPack),
            37 => Some(Self::Marsden),
            38 => Some(Self::Harvey),
            45 => Some(Self::Roks2),
            46 => Some(Self::Roks3),
            50 => Some(Self::Type93),
            51 => Some(Self::Type100),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Handflammpatrone => "Handflammpatrone",
            Self::FmW41 => "FmW 41",
            Self::M1a1 => "M1A1",
            Self::M2a17 => "M2A1-7",
            Self::M9a17 => "M9A1-7",
            Self::Lpo50 => "LPO-50",
            Self::KPattern => "K Pattern",
            Self::PortableNo2AckPack => "Portable, No 2 Ack Pack",
            Self::Marsden => "Marsden",
            Self::Harvey => "Harvey",
            Self::Roks2 => "ROKS-2",
            Self::Roks3 => "ROKS-3",
            Self::Type93 => "Type-93",
            Self::Type100 => "Type-100",
        }
    }
}


impl Marshal for LifeFormHumanSpecificFlameThrowers {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificFlameThrowers {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificFlameThrowers {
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
        let original = LifeFormHumanSpecificFlameThrowers::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificFlameThrowers::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificFlameThrowers::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificFlameThrowers::Other);
    }
}
