use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Force ID [UID 6] (SISO-REF-010 uid 6)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ForceId {
    #[default]
    Other = 0,
    Friendly = 1,
    Opposing = 2,
    Neutral = 3,
    Friendly2 = 4,
    Opposing2 = 5,
    Neutral2 = 6,
    Friendly3 = 7,
    Opposing3 = 8,
    Neutral3 = 9,
    Friendly4 = 10,
    Opposing4 = 11,
    Neutral4 = 12,
    Friendly5 = 13,
    Opposing5 = 14,
    Neutral5 = 15,
    Friendly6 = 16,
    Opposing6 = 17,
    Neutral6 = 18,
    Friendly7 = 19,
    Opposing7 = 20,
    Neutral7 = 21,
    Friendly8 = 22,
    Opposing8 = 23,
    Neutral8 = 24,
    Friendly9 = 25,
    Opposing9 = 26,
    Neutral9 = 27,
    Friendly10 = 28,
    Opposing10 = 29,
    Neutral10 = 30,
}

impl ForceId {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Friendly),
            2 => Some(Self::Opposing),
            3 => Some(Self::Neutral),
            4 => Some(Self::Friendly2),
            5 => Some(Self::Opposing2),
            6 => Some(Self::Neutral2),
            7 => Some(Self::Friendly3),
            8 => Some(Self::Opposing3),
            9 => Some(Self::Neutral3),
            10 => Some(Self::Friendly4),
            11 => Some(Self::Opposing4),
            12 => Some(Self::Neutral4),
            13 => Some(Self::Friendly5),
            14 => Some(Self::Opposing5),
            15 => Some(Self::Neutral5),
            16 => Some(Self::Friendly6),
            17 => Some(Self::Opposing6),
            18 => Some(Self::Neutral6),
            19 => Some(Self::Friendly7),
            20 => Some(Self::Opposing7),
            21 => Some(Self::Neutral7),
            22 => Some(Self::Friendly8),
            23 => Some(Self::Opposing8),
            24 => Some(Self::Neutral8),
            25 => Some(Self::Friendly9),
            26 => Some(Self::Opposing9),
            27 => Some(Self::Neutral9),
            28 => Some(Self::Friendly10),
            29 => Some(Self::Opposing10),
            30 => Some(Self::Neutral10),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Friendly => "Friendly",
            Self::Opposing => "Opposing",
            Self::Neutral => "Neutral",
            Self::Friendly2 => "Friendly 2",
            Self::Opposing2 => "Opposing 2",
            Self::Neutral2 => "Neutral 2",
            Self::Friendly3 => "Friendly 3",
            Self::Opposing3 => "Opposing 3",
            Self::Neutral3 => "Neutral 3",
            Self::Friendly4 => "Friendly 4",
            Self::Opposing4 => "Opposing 4",
            Self::Neutral4 => "Neutral 4",
            Self::Friendly5 => "Friendly 5",
            Self::Opposing5 => "Opposing 5",
            Self::Neutral5 => "Neutral 5",
            Self::Friendly6 => "Friendly 6",
            Self::Opposing6 => "Opposing 6",
            Self::Neutral6 => "Neutral 6",
            Self::Friendly7 => "Friendly 7",
            Self::Opposing7 => "Opposing 7",
            Self::Neutral7 => "Neutral 7",
            Self::Friendly8 => "Friendly 8",
            Self::Opposing8 => "Opposing 8",
            Self::Neutral8 => "Neutral 8",
            Self::Friendly9 => "Friendly 9",
            Self::Opposing9 => "Opposing 9",
            Self::Neutral9 => "Neutral 9",
            Self::Friendly10 => "Friendly 10",
            Self::Opposing10 => "Opposing 10",
            Self::Neutral10 => "Neutral 10",
        }
    }
}


impl Marshal for ForceId {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ForceId {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for ForceId {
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
        let original = ForceId::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ForceId::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ForceId::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ForceId::Other);
    }
}
