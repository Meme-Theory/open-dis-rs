use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IFF-System Type [UID 82] (SISO-REF-010 uid 82)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IffSystemType {
    #[default]
    NotUsed = 0,
    MarkXXiiAtcrbsTransponder = 1,
    MarkXXiiAtcrbsInterrogator = 2,
    SovietTransponder = 3,
    SovietInterrogator = 4,
    RrbTransponder = 5,
    MarkXiiaInterrogator = 6,
    Mode5Interrogator = 7,
    ModeSInterrogator = 8,
    MarkXiiaTransponder = 9,
    Mode5Transponder = 10,
    ModeSTransponder = 11,
    MarkXiiaCombinedInterrogatorTransponder = 12,
    MarkXiiCombinedInterrogatorTransponder = 13,
    TcasAcasTransceiver = 14,
}

impl IffSystemType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotUsed),
            1 => Some(Self::MarkXXiiAtcrbsTransponder),
            2 => Some(Self::MarkXXiiAtcrbsInterrogator),
            3 => Some(Self::SovietTransponder),
            4 => Some(Self::SovietInterrogator),
            5 => Some(Self::RrbTransponder),
            6 => Some(Self::MarkXiiaInterrogator),
            7 => Some(Self::Mode5Interrogator),
            8 => Some(Self::ModeSInterrogator),
            9 => Some(Self::MarkXiiaTransponder),
            10 => Some(Self::Mode5Transponder),
            11 => Some(Self::ModeSTransponder),
            12 => Some(Self::MarkXiiaCombinedInterrogatorTransponder),
            13 => Some(Self::MarkXiiCombinedInterrogatorTransponder),
            14 => Some(Self::TcasAcasTransceiver),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotUsed => "Not Used (Invalid Value)",
            Self::MarkXXiiAtcrbsTransponder => "Mark X/XII/ATCRBS Transponder",
            Self::MarkXXiiAtcrbsInterrogator => "Mark X/XII/ATCRBS Interrogator",
            Self::SovietTransponder => "Soviet Transponder",
            Self::SovietInterrogator => "Soviet Interrogator",
            Self::RrbTransponder => "RRB Transponder",
            Self::MarkXiiaInterrogator => "Mark XIIA Interrogator",
            Self::Mode5Interrogator => "Mode 5 Interrogator",
            Self::ModeSInterrogator => "Mode S Interrogator",
            Self::MarkXiiaTransponder => "Mark XIIA Transponder",
            Self::Mode5Transponder => "Mode 5 Transponder",
            Self::ModeSTransponder => "Mode S Transponder",
            Self::MarkXiiaCombinedInterrogatorTransponder => "Mark XIIA Combined Interrogator/Transponder (CIT)",
            Self::MarkXiiCombinedInterrogatorTransponder => "Mark XII Combined Interrogator/Transponder (CIT)",
            Self::TcasAcasTransceiver => "TCAS/ACAS Transceiver",
        }
    }
}


impl Marshal for IffSystemType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IffSystemType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotUsed))
    }
}

impl PduSize for IffSystemType {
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
        let original = IffSystemType::NotUsed;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IffSystemType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IffSystemType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IffSystemType::NotUsed);
    }
}
