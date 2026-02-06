use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Backpack Equipment [UID 532] (SISO-REF-010 uid 532)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BackpackEquipment {
    #[default]
    None = 0,
    DayPack = 1,
    WaterCarrier = 2,
    SmallOutFrameBackpack = 10,
    MediumOutFrameBackpack = 11,
    LargeOutFrameBackpack = 12,
    SmallInFrameBackpack = 20,
    MediumInFrameBackpack = 21,
    LargeInFrameBackpack = 22,
    SniperRifleBackpack = 30,
    BackpackRadio = 40,
    ParachuteCircularNotDeployed = 100,
    ParachuteCircularDeploying = 101,
    ParachuteCircularDeployed = 102,
    ParachuteRectangularNotDeployed = 103,
    ParachuteRectangularDeploying = 104,
    ParachuteRectangularDeployed = 105,
}

impl BackpackEquipment {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::DayPack),
            2 => Some(Self::WaterCarrier),
            10 => Some(Self::SmallOutFrameBackpack),
            11 => Some(Self::MediumOutFrameBackpack),
            12 => Some(Self::LargeOutFrameBackpack),
            20 => Some(Self::SmallInFrameBackpack),
            21 => Some(Self::MediumInFrameBackpack),
            22 => Some(Self::LargeInFrameBackpack),
            30 => Some(Self::SniperRifleBackpack),
            40 => Some(Self::BackpackRadio),
            100 => Some(Self::ParachuteCircularNotDeployed),
            101 => Some(Self::ParachuteCircularDeploying),
            102 => Some(Self::ParachuteCircularDeployed),
            103 => Some(Self::ParachuteRectangularNotDeployed),
            104 => Some(Self::ParachuteRectangularDeploying),
            105 => Some(Self::ParachuteRectangularDeployed),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::DayPack => "Day Pack",
            Self::WaterCarrier => "Water Carrier",
            Self::SmallOutFrameBackpack => "Small Out-frame Backpack",
            Self::MediumOutFrameBackpack => "Medium Out-frame Backpack",
            Self::LargeOutFrameBackpack => "Large Out-frame Backpack",
            Self::SmallInFrameBackpack => "Small In-frame Backpack",
            Self::MediumInFrameBackpack => "Medium In-frame Backpack",
            Self::LargeInFrameBackpack => "Large In-frame Backpack",
            Self::SniperRifleBackpack => "Sniper Rifle Backpack",
            Self::BackpackRadio => "Backpack Radio",
            Self::ParachuteCircularNotDeployed => "Parachute - Circular - Not Deployed",
            Self::ParachuteCircularDeploying => "Parachute - Circular - Deploying",
            Self::ParachuteCircularDeployed => "Parachute - Circular - Deployed",
            Self::ParachuteRectangularNotDeployed => "Parachute - Rectangular - Not Deployed",
            Self::ParachuteRectangularDeploying => "Parachute - Rectangular - Deploying",
            Self::ParachuteRectangularDeployed => "Parachute - Rectangular - Deployed",
        }
    }
}


impl Marshal for BackpackEquipment {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for BackpackEquipment {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for BackpackEquipment {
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
        let original = BackpackEquipment::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = BackpackEquipment::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = BackpackEquipment::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, BackpackEquipment::None);
    }
}
