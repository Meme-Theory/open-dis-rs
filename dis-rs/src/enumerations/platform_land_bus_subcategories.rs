use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Land-Bus Subcategories [UID 429] (SISO-REF-010 uid 429)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformLandBusSubcategories {
    #[default]
    Other = 0,
    Commuter = 1,
    Commuter2 = 2,
    Shuttle = 3,
    DoubleDecker = 4,
    Guided = 5,
    Kneeling = 6,
    Midibus = 7,
    Minibus = 8,
    MiniWheelchair = 9,
    Motorcoach = 10,
    PrisonBus = 11,
    Schoolbus = 12,
    SchoolWheelchair = 13,
    Tour = 14,
    TramParkingLot = 15,
    Trolley = 16,
    AirportTransport = 17,
    Articulated = 18,
}

impl PlatformLandBusSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Commuter),
            2 => Some(Self::Commuter2),
            3 => Some(Self::Shuttle),
            4 => Some(Self::DoubleDecker),
            5 => Some(Self::Guided),
            6 => Some(Self::Kneeling),
            7 => Some(Self::Midibus),
            8 => Some(Self::Minibus),
            9 => Some(Self::MiniWheelchair),
            10 => Some(Self::Motorcoach),
            11 => Some(Self::PrisonBus),
            12 => Some(Self::Schoolbus),
            13 => Some(Self::SchoolWheelchair),
            14 => Some(Self::Tour),
            15 => Some(Self::TramParkingLot),
            16 => Some(Self::Trolley),
            17 => Some(Self::AirportTransport),
            18 => Some(Self::Articulated),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Commuter => "Commuter (Flat Nose)",
            Self::Commuter2 => "Commuter (Snout Nose)",
            Self::Shuttle => "Shuttle",
            Self::DoubleDecker => "Double Decker",
            Self::Guided => "Guided",
            Self::Kneeling => "Kneeling",
            Self::Midibus => "Midibus",
            Self::Minibus => "Minibus",
            Self::MiniWheelchair => "Mini Wheelchair",
            Self::Motorcoach => "Motorcoach",
            Self::PrisonBus => "Prison Bus",
            Self::Schoolbus => "Schoolbus",
            Self::SchoolWheelchair => "School Wheelchair",
            Self::Tour => "Tour",
            Self::TramParkingLot => "Tram Parking Lot",
            Self::Trolley => "Trolley",
            Self::AirportTransport => "Airport Transport",
            Self::Articulated => "Articulated (Multi-Unit)",
        }
    }
}


impl Marshal for PlatformLandBusSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformLandBusSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformLandBusSubcategories {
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
        let original = PlatformLandBusSubcategories::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformLandBusSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformLandBusSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformLandBusSubcategories::Other);
    }
}
