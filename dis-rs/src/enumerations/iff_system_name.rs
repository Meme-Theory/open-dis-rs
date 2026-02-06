use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IFF-System Name [UID 83] (SISO-REF-010 uid 83)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IffSystemName {
    #[default]
    NotUsed = 0,
    GenericMarkX = 1,
    GenericMarkXii = 2,
    GenericAtcrbs = 3,
    GenericSoviet = 4,
    GenericModeS = 5,
    GenericMarkXXiiAtcrbs = 6,
    GenericMarkXXiiAtcrbsModeS = 7,
    Ari5954 = 8,
    Ari5983 = 9,
    GenericRrb = 10,
    GenericMarkXiia = 11,
    GenericMode5 = 12,
    GenericMarkXiiaCombinedInterrogatorTransponder = 13,
    GenericMarkXiiCombinedInterrogatorTransponder = 14,
    GenericTcasIAcasITransceiver = 15,
    GenericTcasIiAcasIiTransceiver = 16,
    GenericMarkX2 = 17,
    GenericMarkX3 = 18,
}

impl IffSystemName {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotUsed),
            1 => Some(Self::GenericMarkX),
            2 => Some(Self::GenericMarkXii),
            3 => Some(Self::GenericAtcrbs),
            4 => Some(Self::GenericSoviet),
            5 => Some(Self::GenericModeS),
            6 => Some(Self::GenericMarkXXiiAtcrbs),
            7 => Some(Self::GenericMarkXXiiAtcrbsModeS),
            8 => Some(Self::Ari5954),
            9 => Some(Self::Ari5983),
            10 => Some(Self::GenericRrb),
            11 => Some(Self::GenericMarkXiia),
            12 => Some(Self::GenericMode5),
            13 => Some(Self::GenericMarkXiiaCombinedInterrogatorTransponder),
            14 => Some(Self::GenericMarkXiiCombinedInterrogatorTransponder),
            15 => Some(Self::GenericTcasIAcasITransceiver),
            16 => Some(Self::GenericTcasIiAcasIiTransceiver),
            17 => Some(Self::GenericMarkX2),
            18 => Some(Self::GenericMarkX3),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotUsed => "Not Used (Invalid Value)",
            Self::GenericMarkX => "Generic Mark X",
            Self::GenericMarkXii => "Generic Mark XII",
            Self::GenericAtcrbs => "Generic ATCRBS",
            Self::GenericSoviet => "Generic Soviet",
            Self::GenericModeS => "Generic Mode S",
            Self::GenericMarkXXiiAtcrbs => "Generic Mark X/XII/ATCRBS",
            Self::GenericMarkXXiiAtcrbsModeS => "Generic Mark X/XII/ATCRBS/Mode S",
            Self::Ari5954 => "ARI 5954 (RRB)",
            Self::Ari5983 => "ARI 5983 (RRB)",
            Self::GenericRrb => "Generic RRB",
            Self::GenericMarkXiia => "Generic Mark XIIA",
            Self::GenericMode5 => "Generic Mode 5",
            Self::GenericMarkXiiaCombinedInterrogatorTransponder => "Generic Mark XIIA Combined Interrogator/Transponder (CIT)",
            Self::GenericMarkXiiCombinedInterrogatorTransponder => "Generic Mark XII Combined Interrogator/Transponder (CIT)",
            Self::GenericTcasIAcasITransceiver => "Generic TCAS I/ACAS I Transceiver",
            Self::GenericTcasIiAcasIiTransceiver => "Generic TCAS II/ACAS II Transceiver",
            Self::GenericMarkX2 => "Generic Mark X (A)",
            Self::GenericMarkX3 => "Generic Mark X (SIF)",
        }
    }
}


impl Marshal for IffSystemName {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IffSystemName {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotUsed))
    }
}

impl PduSize for IffSystemName {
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
        let original = IffSystemName::NotUsed;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IffSystemName::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IffSystemName::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IffSystemName::NotUsed);
    }
}
