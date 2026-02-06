use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Land-Trailer Subcategories [UID 436] (SISO-REF-010 uid 436)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformLandTrailerSubcategories {
    #[default]
    Other = 0,
    TrailerFlatbed = 1,
    TrailerContainer = 2,
    TrailerContainerRefrigerated = 3,
    TrailerDouble = 4,
    TrailerAutoTransport = 5,
    TrailerArticulated = 6,
    TrailerTanker = 7,
    TrailerTankerSmall = 8,
    TrailerTankerLarge = 9,
    TrailerTankerGasoline = 10,
    TrailerTankerMilk = 11,
    TrailerTankerWater = 12,
    TrailerTankerSeptic = 13,
    TrailerBoat = 14,
    TrailerBoatSmall = 15,
    TrailerBoatLarge = 16,
    TrailerRecreational = 17,
    TrailerRecreationalConventional = 18,
    TrailerRecreationalTravelExpandable = 19,
    TrailerRecreationalFifthWheelTravel = 20,
    TrailerRecreationalFoldingCamping = 21,
    TrailerRecreationalTruckCamper = 22,
    TrailerAerostatMooringPlatform = 23,
    TrailerHousehold = 24,
    TrailerKitchen = 25,
    TrailerUltraLightAircraft = 26,
    TrailerHeavyEquipment = 27,
}

impl PlatformLandTrailerSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::TrailerFlatbed),
            2 => Some(Self::TrailerContainer),
            3 => Some(Self::TrailerContainerRefrigerated),
            4 => Some(Self::TrailerDouble),
            5 => Some(Self::TrailerAutoTransport),
            6 => Some(Self::TrailerArticulated),
            7 => Some(Self::TrailerTanker),
            8 => Some(Self::TrailerTankerSmall),
            9 => Some(Self::TrailerTankerLarge),
            10 => Some(Self::TrailerTankerGasoline),
            11 => Some(Self::TrailerTankerMilk),
            12 => Some(Self::TrailerTankerWater),
            13 => Some(Self::TrailerTankerSeptic),
            14 => Some(Self::TrailerBoat),
            15 => Some(Self::TrailerBoatSmall),
            16 => Some(Self::TrailerBoatLarge),
            17 => Some(Self::TrailerRecreational),
            18 => Some(Self::TrailerRecreationalConventional),
            19 => Some(Self::TrailerRecreationalTravelExpandable),
            20 => Some(Self::TrailerRecreationalFifthWheelTravel),
            21 => Some(Self::TrailerRecreationalFoldingCamping),
            22 => Some(Self::TrailerRecreationalTruckCamper),
            23 => Some(Self::TrailerAerostatMooringPlatform),
            24 => Some(Self::TrailerHousehold),
            25 => Some(Self::TrailerKitchen),
            26 => Some(Self::TrailerUltraLightAircraft),
            27 => Some(Self::TrailerHeavyEquipment),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::TrailerFlatbed => "Trailer, Flatbed",
            Self::TrailerContainer => "Trailer, Container",
            Self::TrailerContainerRefrigerated => "Trailer, Container, Refrigerated",
            Self::TrailerDouble => "Trailer, Double",
            Self::TrailerAutoTransport => "Trailer, Auto Transport",
            Self::TrailerArticulated => "Trailer, Articulated",
            Self::TrailerTanker => "Trailer, Tanker",
            Self::TrailerTankerSmall => "Trailer, Tanker, Small",
            Self::TrailerTankerLarge => "Trailer, Tanker, Large",
            Self::TrailerTankerGasoline => "Trailer, Tanker, Gasoline",
            Self::TrailerTankerMilk => "Trailer, Tanker, Milk",
            Self::TrailerTankerWater => "Trailer, Tanker, Water",
            Self::TrailerTankerSeptic => "Trailer, Tanker, Septic",
            Self::TrailerBoat => "Trailer, Boat",
            Self::TrailerBoatSmall => "Trailer, Boat, Small",
            Self::TrailerBoatLarge => "Trailer, Boat, Large",
            Self::TrailerRecreational => "Trailer, Recreational",
            Self::TrailerRecreationalConventional => "Trailer, Recreational, Conventional",
            Self::TrailerRecreationalTravelExpandable => "Trailer, Recreational, Travel Expandable",
            Self::TrailerRecreationalFifthWheelTravel => "Trailer, Recreational, Fifth Wheel Travel",
            Self::TrailerRecreationalFoldingCamping => "Trailer, Recreational, Folding Camping",
            Self::TrailerRecreationalTruckCamper => "Trailer, Recreational, Truck Camper",
            Self::TrailerAerostatMooringPlatform => "Trailer, Aerostat Mooring Platform",
            Self::TrailerHousehold => "Trailer, Household",
            Self::TrailerKitchen => "Trailer, Kitchen",
            Self::TrailerUltraLightAircraft => "Trailer, UltraLight Aircraft",
            Self::TrailerHeavyEquipment => "Trailer, Heavy Equipment",
        }
    }
}


impl Marshal for PlatformLandTrailerSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformLandTrailerSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformLandTrailerSubcategories {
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
        let original = PlatformLandTrailerSubcategories::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformLandTrailerSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformLandTrailerSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformLandTrailerSubcategories::Other);
    }
}
