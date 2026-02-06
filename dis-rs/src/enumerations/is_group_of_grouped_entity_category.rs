use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IsGroupOf-Grouped Entity Category [UID 213] (SISO-REF-010 uid 213)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IsGroupOfGroupedEntityCategory {
    #[default]
    Undefined = 0,
    BasicGroundCombatVehicle = 1,
    EnhancedGroundCombatVehicle = 2,
    BasicGroundCombatSoldier = 3,
    EnhancedGroundCombatSoldier = 4,
    BasicRotorWingAircraft = 5,
    EnhancedRotorWingAircraft = 6,
    BasicFixedWingAircraft = 7,
    EnhancedFixedWingAircraft = 8,
    GroundLogisticsVehicle = 9,
}

impl IsGroupOfGroupedEntityCategory {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Undefined),
            1 => Some(Self::BasicGroundCombatVehicle),
            2 => Some(Self::EnhancedGroundCombatVehicle),
            3 => Some(Self::BasicGroundCombatSoldier),
            4 => Some(Self::EnhancedGroundCombatSoldier),
            5 => Some(Self::BasicRotorWingAircraft),
            6 => Some(Self::EnhancedRotorWingAircraft),
            7 => Some(Self::BasicFixedWingAircraft),
            8 => Some(Self::EnhancedFixedWingAircraft),
            9 => Some(Self::GroundLogisticsVehicle),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Undefined => "Undefined",
            Self::BasicGroundCombatVehicle => "Basic Ground Combat Vehicle",
            Self::EnhancedGroundCombatVehicle => "Enhanced Ground Combat Vehicle",
            Self::BasicGroundCombatSoldier => "Basic Ground Combat Soldier",
            Self::EnhancedGroundCombatSoldier => "Enhanced Ground Combat Soldier",
            Self::BasicRotorWingAircraft => "Basic Rotor Wing Aircraft",
            Self::EnhancedRotorWingAircraft => "Enhanced Rotor Wing Aircraft",
            Self::BasicFixedWingAircraft => "Basic Fixed Wing Aircraft",
            Self::EnhancedFixedWingAircraft => "Enhanced Fixed Wing Aircraft",
            Self::GroundLogisticsVehicle => "Ground Logistics Vehicle",
        }
    }
}


impl Marshal for IsGroupOfGroupedEntityCategory {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IsGroupOfGroupedEntityCategory {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Undefined))
    }
}

impl PduSize for IsGroupOfGroupedEntityCategory {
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
        let original = IsGroupOfGroupedEntityCategory::Undefined;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IsGroupOfGroupedEntityCategory::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IsGroupOfGroupedEntityCategory::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IsGroupOfGroupedEntityCategory::Undefined);
    }
}
