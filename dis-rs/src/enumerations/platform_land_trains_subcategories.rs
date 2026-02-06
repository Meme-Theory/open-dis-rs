use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Land-Trains Subcategories [UID 439] (SISO-REF-010 uid 439)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformLandTrainsSubcategories {
    #[default]
    Other = 0,
    Engine = 1,
    BoxCar = 2,
    Tanker = 3,
    Flatcar = 4,
    Caboose = 5,
    PassengerCar = 6,
    Hopper = 7,
}

impl PlatformLandTrainsSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Engine),
            2 => Some(Self::BoxCar),
            3 => Some(Self::Tanker),
            4 => Some(Self::Flatcar),
            5 => Some(Self::Caboose),
            6 => Some(Self::PassengerCar),
            7 => Some(Self::Hopper),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Engine => "Engine (Locomotive)",
            Self::BoxCar => "Box Car",
            Self::Tanker => "Tanker",
            Self::Flatcar => "Flatcar",
            Self::Caboose => "Caboose",
            Self::PassengerCar => "Passenger Car",
            Self::Hopper => "Hopper",
        }
    }
}


impl Marshal for PlatformLandTrainsSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformLandTrainsSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformLandTrainsSubcategories {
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
        let original = PlatformLandTrainsSubcategories::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformLandTrainsSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformLandTrainsSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformLandTrainsSubcategories::Other);
    }
}
