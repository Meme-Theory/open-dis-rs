use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Entity Association-Association Type [UID 330] (SISO-REF-010 uid 330)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EntityAssociationAssociationType {
    #[default]
    Other = 0,
    TargetEntity = 1,
    TargetLocation = 2,
    HomeBaseLocation = 3,
    CapPointLocation = 4,
    FlightLeader = 5,
    FlightMember = 6,
    IpPoint = 7,
    RendezvousPoint = 8,
    OnStationLocation = 9,
    LandingZoneLocation = 10,
    DownedPilot = 11,
    TankerEntityThatIsCurrentlyRefuelingTheTransferredEntity = 12,
    TankerEntityTheTransferredEntityIsHeadedTowardsToRefuel = 13,
    EntityHeadedTowardsToJoinUpWith = 14,
}

impl EntityAssociationAssociationType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::TargetEntity),
            2 => Some(Self::TargetLocation),
            3 => Some(Self::HomeBaseLocation),
            4 => Some(Self::CapPointLocation),
            5 => Some(Self::FlightLeader),
            6 => Some(Self::FlightMember),
            7 => Some(Self::IpPoint),
            8 => Some(Self::RendezvousPoint),
            9 => Some(Self::OnStationLocation),
            10 => Some(Self::LandingZoneLocation),
            11 => Some(Self::DownedPilot),
            12 => Some(Self::TankerEntityThatIsCurrentlyRefuelingTheTransferredEntity),
            13 => Some(Self::TankerEntityTheTransferredEntityIsHeadedTowardsToRefuel),
            14 => Some(Self::EntityHeadedTowardsToJoinUpWith),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::TargetEntity => "Target Entity",
            Self::TargetLocation => "Target Location",
            Self::HomeBaseLocation => "Home Base Location",
            Self::CapPointLocation => "CAP Point Location",
            Self::FlightLeader => "Flight Leader",
            Self::FlightMember => "Flight Member",
            Self::IpPoint => "IP Point",
            Self::RendezvousPoint => "Rendezvous Point",
            Self::OnStationLocation => "On-Station Location",
            Self::LandingZoneLocation => "Landing Zone Location",
            Self::DownedPilot => "Downed Pilot",
            Self::TankerEntityThatIsCurrentlyRefuelingTheTransferredEntity => "Tanker Entity that Is Currently Refueling the Transferred Entity",
            Self::TankerEntityTheTransferredEntityIsHeadedTowardsToRefuel => "Tanker Entity the Transferred Entity Is Headed towards to Refuel",
            Self::EntityHeadedTowardsToJoinUpWith => "Entity Headed towards to Join Up With",
        }
    }
}


impl Marshal for EntityAssociationAssociationType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EntityAssociationAssociationType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for EntityAssociationAssociationType {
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
        let original = EntityAssociationAssociationType::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EntityAssociationAssociationType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EntityAssociationAssociationType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EntityAssociationAssociationType::Other);
    }
}
