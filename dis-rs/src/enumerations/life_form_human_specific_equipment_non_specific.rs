use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Equipment, Non-specific [UID 529] (SISO-REF-010 uid 529)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificEquipmentNonSpecific {
    #[default]
    Other = 0,
    Toolbox = 1,
    _5GallonWaterCan = 2,
    _5GallonGasCan = 3,
    _5GallonBucket = 4,
    WheelBarrow = 5,
    Shovel = 10,
    Rake = 11,
    Pick = 12,
    SledgeHammer = 13,
    CanoePaddle = 14,
    AmmoBox = 20,
    CardboardBox = 21,
    Binoculars = 30,
    SpottingScope = 31,
}

impl LifeFormHumanSpecificEquipmentNonSpecific {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Toolbox),
            2 => Some(Self::_5GallonWaterCan),
            3 => Some(Self::_5GallonGasCan),
            4 => Some(Self::_5GallonBucket),
            5 => Some(Self::WheelBarrow),
            10 => Some(Self::Shovel),
            11 => Some(Self::Rake),
            12 => Some(Self::Pick),
            13 => Some(Self::SledgeHammer),
            14 => Some(Self::CanoePaddle),
            20 => Some(Self::AmmoBox),
            21 => Some(Self::CardboardBox),
            30 => Some(Self::Binoculars),
            31 => Some(Self::SpottingScope),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Toolbox => "Toolbox",
            Self::_5GallonWaterCan => "5 Gallon Water Can",
            Self::_5GallonGasCan => "5 Gallon Gas Can",
            Self::_5GallonBucket => "5 Gallon Bucket",
            Self::WheelBarrow => "Wheel Barrow",
            Self::Shovel => "Shovel",
            Self::Rake => "Rake",
            Self::Pick => "Pick",
            Self::SledgeHammer => "Sledge Hammer",
            Self::CanoePaddle => "Canoe Paddle",
            Self::AmmoBox => "Ammo Box",
            Self::CardboardBox => "Cardboard Box",
            Self::Binoculars => "Binoculars",
            Self::SpottingScope => "Spotting Scope",
        }
    }
}


impl Marshal for LifeFormHumanSpecificEquipmentNonSpecific {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificEquipmentNonSpecific {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificEquipmentNonSpecific {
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
        let original = LifeFormHumanSpecificEquipmentNonSpecific::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificEquipmentNonSpecific::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificEquipmentNonSpecific::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificEquipmentNonSpecific::Other);
    }
}
