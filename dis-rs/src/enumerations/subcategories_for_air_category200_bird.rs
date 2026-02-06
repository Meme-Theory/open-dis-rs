use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Subcategories for Air Category 200 - Bird [UID 110] (SISO-REF-010 uid 110)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SubcategoriesForAirCategory200Bird {
    #[default]
    Penguin = 1,
    Seagull = 2,
    Pelican = 3,
    Albatross = 4,
    Swan = 5,
    Cormorant = 6,
    Heron = 7,
    Crane = 8,
    Osprey = 9,
    Loon = 10,
    Stork = 11,
    Flamingo = 12,
    Duck = 13,
    Ostrich = 20,
    Emu = 21,
    Chicken = 22,
    BlackBird = 30,
    Starling = 31,
    Budgerigar = 32,
    CanadianGoose = 40,
    Crow = 41,
    Eagle = 50,
    Vulture = 55,
    Falcon = 60,
    Hawk = 65,
    Owl = 70,
    Kite = 80,
}

impl SubcategoriesForAirCategory200Bird {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Penguin),
            2 => Some(Self::Seagull),
            3 => Some(Self::Pelican),
            4 => Some(Self::Albatross),
            5 => Some(Self::Swan),
            6 => Some(Self::Cormorant),
            7 => Some(Self::Heron),
            8 => Some(Self::Crane),
            9 => Some(Self::Osprey),
            10 => Some(Self::Loon),
            11 => Some(Self::Stork),
            12 => Some(Self::Flamingo),
            13 => Some(Self::Duck),
            20 => Some(Self::Ostrich),
            21 => Some(Self::Emu),
            22 => Some(Self::Chicken),
            30 => Some(Self::BlackBird),
            31 => Some(Self::Starling),
            32 => Some(Self::Budgerigar),
            40 => Some(Self::CanadianGoose),
            41 => Some(Self::Crow),
            50 => Some(Self::Eagle),
            55 => Some(Self::Vulture),
            60 => Some(Self::Falcon),
            65 => Some(Self::Hawk),
            70 => Some(Self::Owl),
            80 => Some(Self::Kite),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Penguin => "Penguin",
            Self::Seagull => "Seagull",
            Self::Pelican => "Pelican",
            Self::Albatross => "Albatross",
            Self::Swan => "Swan",
            Self::Cormorant => "Cormorant",
            Self::Heron => "Heron",
            Self::Crane => "Crane",
            Self::Osprey => "Osprey",
            Self::Loon => "Loon",
            Self::Stork => "Stork",
            Self::Flamingo => "Flamingo",
            Self::Duck => "Duck",
            Self::Ostrich => "Ostrich",
            Self::Emu => "Emu",
            Self::Chicken => "Chicken",
            Self::BlackBird => "Black Bird",
            Self::Starling => "Starling",
            Self::Budgerigar => "Budgerigar (Parakeet)",
            Self::CanadianGoose => "Canadian Goose",
            Self::Crow => "Crow",
            Self::Eagle => "Eagle",
            Self::Vulture => "Vulture",
            Self::Falcon => "Falcon",
            Self::Hawk => "Hawk",
            Self::Owl => "Owl",
            Self::Kite => "Kite",
        }
    }
}


impl Marshal for SubcategoriesForAirCategory200Bird {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SubcategoriesForAirCategory200Bird {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Penguin))
    }
}

impl PduSize for SubcategoriesForAirCategory200Bird {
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
        let original = SubcategoriesForAirCategory200Bird::Penguin;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = SubcategoriesForAirCategory200Bird::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SubcategoriesForAirCategory200Bird::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SubcategoriesForAirCategory200Bird::Penguin);
    }
}
