use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Minefield-Sensor Types-Optical [UID 194] (SISO-REF-010 uid 194)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MinefieldSensorTypesOptical {
    #[default]
    UnaidedEyeActivelySearching = 0,
    UnaidedEyeNotActivelySearching = 1,
    Binoculars = 2,
    ImageIntensifier = 3,
    HmmwvOccupantActivelySearching = 4,
    HmmwvOccupantNotActivelySearching = 5,
    TruckOccupantActivelySearching = 6,
    TruckOccupantNotActivelySearching = 7,
    TrackedVehicleOccupantClosedHatchActivelySearching = 8,
    TrackedVehicleOccupantClosedHatchNotActivelySearching = 9,
    TrackedVehicleOccupantOpenHatchActivelySearching = 10,
    TrackedVehicleOccupantOpenHatchNotActivelySearching = 11,
}

impl MinefieldSensorTypesOptical {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::UnaidedEyeActivelySearching),
            1 => Some(Self::UnaidedEyeNotActivelySearching),
            2 => Some(Self::Binoculars),
            3 => Some(Self::ImageIntensifier),
            4 => Some(Self::HmmwvOccupantActivelySearching),
            5 => Some(Self::HmmwvOccupantNotActivelySearching),
            6 => Some(Self::TruckOccupantActivelySearching),
            7 => Some(Self::TruckOccupantNotActivelySearching),
            8 => Some(Self::TrackedVehicleOccupantClosedHatchActivelySearching),
            9 => Some(Self::TrackedVehicleOccupantClosedHatchNotActivelySearching),
            10 => Some(Self::TrackedVehicleOccupantOpenHatchActivelySearching),
            11 => Some(Self::TrackedVehicleOccupantOpenHatchNotActivelySearching),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::UnaidedEyeActivelySearching => "Unaided Eye, Actively Searching",
            Self::UnaidedEyeNotActivelySearching => "Unaided Eye, Not Actively Searching",
            Self::Binoculars => "Binoculars",
            Self::ImageIntensifier => "Image Intensifier",
            Self::HmmwvOccupantActivelySearching => "HMMWV occupant, Actively Searching",
            Self::HmmwvOccupantNotActivelySearching => "HMMWV occupant, Not Actively Searching",
            Self::TruckOccupantActivelySearching => "Truck occupant, Actively Searching",
            Self::TruckOccupantNotActivelySearching => "Truck occupant, Not Actively Searching",
            Self::TrackedVehicleOccupantClosedHatchActivelySearching => "Tracked vehicle occupant, closed hatch, Actively Searching",
            Self::TrackedVehicleOccupantClosedHatchNotActivelySearching => "Tracked vehicle occupant, closed hatch, Not Actively Searching",
            Self::TrackedVehicleOccupantOpenHatchActivelySearching => "Tracked vehicle occupant, open hatch, Actively Searching",
            Self::TrackedVehicleOccupantOpenHatchNotActivelySearching => "Tracked vehicle occupant, open hatch, Not Actively Searching",
        }
    }
}


impl Marshal for MinefieldSensorTypesOptical {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for MinefieldSensorTypesOptical {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::UnaidedEyeActivelySearching))
    }
}

impl PduSize for MinefieldSensorTypesOptical {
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
        let original = MinefieldSensorTypesOptical::UnaidedEyeActivelySearching;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = MinefieldSensorTypesOptical::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = MinefieldSensorTypesOptical::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, MinefieldSensorTypesOptical::UnaidedEyeActivelySearching);
    }
}
