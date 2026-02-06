use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Marking Type [UID 599] (SISO-REF-010 uid 599)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MarkingType {
    #[default]
    None = 0,
    GeneralMarking = 1,
    CallSign = 2,
    TailNumber = 3,
    LicensePlateNumberPlateVehicleRegistrationPlate = 4,
    MarineVessel = 5,
    HullNumber = 6,
    InternationalMaritimeOrganization = 7,
    MaritimeMobileServiceIdentity = 8,
    HullClassificationSymbol = 9,
    TacticalNumber = 10,
    UniqueVesselIdentifier = 11,
}

impl MarkingType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::GeneralMarking),
            2 => Some(Self::CallSign),
            3 => Some(Self::TailNumber),
            4 => Some(Self::LicensePlateNumberPlateVehicleRegistrationPlate),
            5 => Some(Self::MarineVessel),
            6 => Some(Self::HullNumber),
            7 => Some(Self::InternationalMaritimeOrganization),
            8 => Some(Self::MaritimeMobileServiceIdentity),
            9 => Some(Self::HullClassificationSymbol),
            10 => Some(Self::TacticalNumber),
            11 => Some(Self::UniqueVesselIdentifier),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::GeneralMarking => "General Marking",
            Self::CallSign => "Call Sign",
            Self::TailNumber => "Tail Number",
            Self::LicensePlateNumberPlateVehicleRegistrationPlate => "License Plate/Number Plate/Vehicle Registration Plate",
            Self::MarineVessel => "Marine Vessel",
            Self::HullNumber => "Hull Number",
            Self::InternationalMaritimeOrganization => "International Maritime Organization (IMO) Number",
            Self::MaritimeMobileServiceIdentity => "Maritime Mobile Service Identity (MMSI)",
            Self::HullClassificationSymbol => "Hull Classification Symbol",
            Self::TacticalNumber => "Tactical Number",
            Self::UniqueVesselIdentifier => "Unique Vessel Identifier (UVI)",
        }
    }
}


impl Marshal for MarkingType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for MarkingType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for MarkingType {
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
        let original = MarkingType::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = MarkingType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = MarkingType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, MarkingType::None);
    }
}
