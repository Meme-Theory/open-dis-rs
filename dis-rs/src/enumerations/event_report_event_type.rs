use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Event Report-Event Type [UID 73] (SISO-REF-010 uid 73)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EventReportEventType {
    #[default]
    Other = 0,
    RanOutOfAmmunition = 2,
    KilledInAction = 3,
    Damage = 4,
    MobilityDisabled = 5,
    FireDisabled = 6,
    RanOutOfFuel = 7,
    EntityInitialization = 8,
    RequestForIndirectFireOrCasMission = 9,
    IndirectFireOrCasFire = 10,
    MinefieldEntry = 11,
    MinefieldDetonation = 12,
    VehicleMasterPowerOn = 13,
    VehicleMasterPowerOff = 14,
    AggregateStateChangeRequested = 15,
    PreventCollisionDetonation = 16,
    OwnershipReport = 17,
    RadarPerception = 18,
    Detect = 19,
}

impl EventReportEventType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            2 => Some(Self::RanOutOfAmmunition),
            3 => Some(Self::KilledInAction),
            4 => Some(Self::Damage),
            5 => Some(Self::MobilityDisabled),
            6 => Some(Self::FireDisabled),
            7 => Some(Self::RanOutOfFuel),
            8 => Some(Self::EntityInitialization),
            9 => Some(Self::RequestForIndirectFireOrCasMission),
            10 => Some(Self::IndirectFireOrCasFire),
            11 => Some(Self::MinefieldEntry),
            12 => Some(Self::MinefieldDetonation),
            13 => Some(Self::VehicleMasterPowerOn),
            14 => Some(Self::VehicleMasterPowerOff),
            15 => Some(Self::AggregateStateChangeRequested),
            16 => Some(Self::PreventCollisionDetonation),
            17 => Some(Self::OwnershipReport),
            18 => Some(Self::RadarPerception),
            19 => Some(Self::Detect),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::RanOutOfAmmunition => "Ran Out of Ammunition",
            Self::KilledInAction => "Killed in Action (KIA)",
            Self::Damage => "Damage",
            Self::MobilityDisabled => "Mobility Disabled",
            Self::FireDisabled => "Fire Disabled",
            Self::RanOutOfFuel => "Ran Out of Fuel",
            Self::EntityInitialization => "Entity Initialization",
            Self::RequestForIndirectFireOrCasMission => "Request for Indirect Fire or CAS Mission",
            Self::IndirectFireOrCasFire => "Indirect Fire or CAS Fire",
            Self::MinefieldEntry => "Minefield Entry",
            Self::MinefieldDetonation => "Minefield Detonation",
            Self::VehicleMasterPowerOn => "Vehicle Master Power On",
            Self::VehicleMasterPowerOff => "Vehicle Master Power Off",
            Self::AggregateStateChangeRequested => "Aggregate State Change Requested",
            Self::PreventCollisionDetonation => "Prevent Collision / Detonation",
            Self::OwnershipReport => "Ownership Report",
            Self::RadarPerception => "Radar Perception",
            Self::Detect => "Detect",
        }
    }
}


impl Marshal for EventReportEventType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EventReportEventType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for EventReportEventType {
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
        let original = EventReportEventType::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EventReportEventType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EventReportEventType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EventReportEventType::Other);
    }
}
