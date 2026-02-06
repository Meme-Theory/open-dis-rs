use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Entity Cleanliness [UID 613] (SISO-REF-010 uid 613)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EntityCleanliness {
    #[default]
    Clean = 0,
    DirtLight = 1,
    DirtModerate = 2,
    DirtHeavy = 3,
    MudLight = 4,
    MudModerate = 5,
    MudHeavy = 6,
    BlackSootLight = 7,
    BlackSootModerate = 8,
    BlackSootHeavy = 9,
    RustLight = 10,
    RustModerate = 11,
    RustHeavy = 12,
}

impl EntityCleanliness {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Clean),
            1 => Some(Self::DirtLight),
            2 => Some(Self::DirtModerate),
            3 => Some(Self::DirtHeavy),
            4 => Some(Self::MudLight),
            5 => Some(Self::MudModerate),
            6 => Some(Self::MudHeavy),
            7 => Some(Self::BlackSootLight),
            8 => Some(Self::BlackSootModerate),
            9 => Some(Self::BlackSootHeavy),
            10 => Some(Self::RustLight),
            11 => Some(Self::RustModerate),
            12 => Some(Self::RustHeavy),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Clean => "Clean",
            Self::DirtLight => "Dirt - Light",
            Self::DirtModerate => "Dirt - Moderate",
            Self::DirtHeavy => "Dirt - Heavy",
            Self::MudLight => "Mud - Light",
            Self::MudModerate => "Mud - Moderate",
            Self::MudHeavy => "Mud - Heavy",
            Self::BlackSootLight => "Black Soot - Light",
            Self::BlackSootModerate => "Black Soot - Moderate",
            Self::BlackSootHeavy => "Black Soot - Heavy",
            Self::RustLight => "Rust - Light",
            Self::RustModerate => "Rust - Moderate",
            Self::RustHeavy => "Rust - Heavy",
        }
    }
}


impl Marshal for EntityCleanliness {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EntityCleanliness {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Clean))
    }
}

impl PduSize for EntityCleanliness {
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
        let original = EntityCleanliness::Clean;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EntityCleanliness::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EntityCleanliness::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EntityCleanliness::Clean);
    }
}
