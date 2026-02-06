use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IsPartOf-Station Name [UID 212] (SISO-REF-010 uid 212)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IsPartOfStationName {
    #[default]
    Other = 0,
    AircraftWingstation = 1,
    ShipsForwardGunmount = 2,
    ShipsForwardGunmount2 = 3,
    ShipsForwardGunmount3 = 4,
    ShipsAftGunmount = 5,
    ShipsAftGunmount2 = 6,
    ShipsAftGunmount3 = 7,
    ForwardTorpedoTube = 8,
    AftTorpedoTube = 9,
    BombBay = 10,
    CargoBay = 11,
    TruckBed = 12,
    TrailerBed = 13,
    WellDeck = 14,
    OnStationRangeAndBearing = 15,
    OnStationXyz = 16,
    AirToAirRefuelingBoom = 17,
    AerialRefuelingReceptacle = 18,
    PortSideRefuelingDrogue = 19,
    StarboardSideRefuelingDrogue = 20,
    CenterRefuelingDrogue = 21,
    AirRefuelingProbe = 22,
}

impl IsPartOfStationName {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::AircraftWingstation),
            2 => Some(Self::ShipsForwardGunmount),
            3 => Some(Self::ShipsForwardGunmount2),
            4 => Some(Self::ShipsForwardGunmount3),
            5 => Some(Self::ShipsAftGunmount),
            6 => Some(Self::ShipsAftGunmount2),
            7 => Some(Self::ShipsAftGunmount3),
            8 => Some(Self::ForwardTorpedoTube),
            9 => Some(Self::AftTorpedoTube),
            10 => Some(Self::BombBay),
            11 => Some(Self::CargoBay),
            12 => Some(Self::TruckBed),
            13 => Some(Self::TrailerBed),
            14 => Some(Self::WellDeck),
            15 => Some(Self::OnStationRangeAndBearing),
            16 => Some(Self::OnStationXyz),
            17 => Some(Self::AirToAirRefuelingBoom),
            18 => Some(Self::AerialRefuelingReceptacle),
            19 => Some(Self::PortSideRefuelingDrogue),
            20 => Some(Self::StarboardSideRefuelingDrogue),
            21 => Some(Self::CenterRefuelingDrogue),
            22 => Some(Self::AirRefuelingProbe),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::AircraftWingstation => "Aircraft Wingstation",
            Self::ShipsForwardGunmount => "Ship's Forward Gunmount (Starboard)",
            Self::ShipsForwardGunmount2 => "Ship's Forward Gunmount (Port)",
            Self::ShipsForwardGunmount3 => "Ship's Forward Gunmount (Centerline)",
            Self::ShipsAftGunmount => "Ship's Aft Gunmount (Starboard)",
            Self::ShipsAftGunmount2 => "Ship's Aft Gunmount (Port)",
            Self::ShipsAftGunmount3 => "Ship's Aft Gunmount (Centerline)",
            Self::ForwardTorpedoTube => "Forward Torpedo Tube",
            Self::AftTorpedoTube => "Aft Torpedo Tube",
            Self::BombBay => "Bomb Bay",
            Self::CargoBay => "Cargo Bay",
            Self::TruckBed => "Truck Bed",
            Self::TrailerBed => "Trailer Bed",
            Self::WellDeck => "Well Deck",
            Self::OnStationRangeAndBearing => "On Station Range and Bearing",
            Self::OnStationXyz => "On Station xyz",
            Self::AirToAirRefuelingBoom => "Air-to-Air Refueling Boom",
            Self::AerialRefuelingReceptacle => "Aerial Refueling Receptacle",
            Self::PortSideRefuelingDrogue => "Port Side Refueling Drogue",
            Self::StarboardSideRefuelingDrogue => "Starboard Side Refueling Drogue",
            Self::CenterRefuelingDrogue => "Center Refueling Drogue",
            Self::AirRefuelingProbe => "Air Refueling Probe",
        }
    }
}


impl Marshal for IsPartOfStationName {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IsPartOfStationName {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for IsPartOfStationName {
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
        let original = IsPartOfStationName::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IsPartOfStationName::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IsPartOfStationName::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IsPartOfStationName::Other);
    }
}
