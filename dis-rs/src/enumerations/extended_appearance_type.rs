use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Extended Appearance Type [UID 142] (SISO-REF-010 uid 142)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ExtendedAppearanceType {
    #[default]
    Other = 0,
    PointObjectBuildingStructure = 1,
    PointObject = 2,
    PointObjectAirBurstGroundBurst = 3,
    PointObjectCrater = 4,
    PointObjectRibbonBridge = 5,
    PointObjectBuildingRubble = 6,
    PointObjectStationaryBridge = 7,
    PointObjectDisturbedEarth = 8,
    PointObjectPothole = 9,
    PointObjectTree = 10,
    LinearObjectTankDitchAndConcertinaWire = 11,
    LinearObjectExhaustSmoke = 12,
    LinearObjectMinefieldLaneMarker = 13,
    LinearObjectBreach = 14,
    LinearObjectWire = 15,
    LinearObjectSpeedBump = 16,
    ArealObjectMinefield = 17,
}

impl ExtendedAppearanceType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::PointObjectBuildingStructure),
            2 => Some(Self::PointObject),
            3 => Some(Self::PointObjectAirBurstGroundBurst),
            4 => Some(Self::PointObjectCrater),
            5 => Some(Self::PointObjectRibbonBridge),
            6 => Some(Self::PointObjectBuildingRubble),
            7 => Some(Self::PointObjectStationaryBridge),
            8 => Some(Self::PointObjectDisturbedEarth),
            9 => Some(Self::PointObjectPothole),
            10 => Some(Self::PointObjectTree),
            11 => Some(Self::LinearObjectTankDitchAndConcertinaWire),
            12 => Some(Self::LinearObjectExhaustSmoke),
            13 => Some(Self::LinearObjectMinefieldLaneMarker),
            14 => Some(Self::LinearObjectBreach),
            15 => Some(Self::LinearObjectWire),
            16 => Some(Self::LinearObjectSpeedBump),
            17 => Some(Self::ArealObjectMinefield),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::PointObjectBuildingStructure => "Point Object - Building/Structure",
            Self::PointObject => "Point Object - Log Crib, Abatis, Vehicle defilade, and Infantry Fighting Position",
            Self::PointObjectAirBurstGroundBurst => "Point Object - Air Burst, Ground Burst",
            Self::PointObjectCrater => "Point Object - Crater",
            Self::PointObjectRibbonBridge => "Point Object - Ribbon Bridge",
            Self::PointObjectBuildingRubble => "Point Object - Building Rubble",
            Self::PointObjectStationaryBridge => "Point Object - Stationary Bridge",
            Self::PointObjectDisturbedEarth => "Point Object - Disturbed Earth",
            Self::PointObjectPothole => "Point Object - Pothole",
            Self::PointObjectTree => "Point Object - Tree",
            Self::LinearObjectTankDitchAndConcertinaWire => "Linear Object - Tank Ditch and Concertina Wire",
            Self::LinearObjectExhaustSmoke => "Linear Object - Exhaust Smoke",
            Self::LinearObjectMinefieldLaneMarker => "Linear Object - Minefield Lane Marker",
            Self::LinearObjectBreach => "Linear Object - Breach",
            Self::LinearObjectWire => "Linear Object - Wire",
            Self::LinearObjectSpeedBump => "Linear Object - Speed Bump",
            Self::ArealObjectMinefield => "Areal Object - Minefield",
        }
    }
}


impl Marshal for ExtendedAppearanceType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ExtendedAppearanceType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for ExtendedAppearanceType {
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
        let original = ExtendedAppearanceType::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ExtendedAppearanceType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ExtendedAppearanceType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ExtendedAppearanceType::Other);
    }
}
