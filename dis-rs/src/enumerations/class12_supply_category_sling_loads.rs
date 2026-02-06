use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Class 12 Supply Category - Sling Loads (Non Doctrinal) [UID 612] (SISO-REF-010 uid 612)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Class12SupplyCategorySlingLoads {
    #[default]
    Other = 1,
    SlingLoadBlivet = 2,
    SlingLoadCrate = 3,
    SlingLoadWaterBucket = 4,
    SlingLoadVehicles = 5,
    SlingLoadHowitzer = 6,
    SlingLoadCollapsible = 7,
    SlingLoadBladder = 8,
    SlingLoadPalletOfCrates = 9,
    SlingLoadHelicopters = 10,
    SlingLoadHoist = 11,
    SlingLoadConcreteBlock = 12,
    SlingLoadTrailers = 13,
}

impl Class12SupplyCategorySlingLoads {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Other),
            2 => Some(Self::SlingLoadBlivet),
            3 => Some(Self::SlingLoadCrate),
            4 => Some(Self::SlingLoadWaterBucket),
            5 => Some(Self::SlingLoadVehicles),
            6 => Some(Self::SlingLoadHowitzer),
            7 => Some(Self::SlingLoadCollapsible),
            8 => Some(Self::SlingLoadBladder),
            9 => Some(Self::SlingLoadPalletOfCrates),
            10 => Some(Self::SlingLoadHelicopters),
            11 => Some(Self::SlingLoadHoist),
            12 => Some(Self::SlingLoadConcreteBlock),
            13 => Some(Self::SlingLoadTrailers),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::SlingLoadBlivet => "Sling Load, Blivet",
            Self::SlingLoadCrate => "Sling Load, Crate",
            Self::SlingLoadWaterBucket => "Sling Load, Water Bucket",
            Self::SlingLoadVehicles => "Sling Load, Vehicles",
            Self::SlingLoadHowitzer => "Sling Load, Howitzer",
            Self::SlingLoadCollapsible => "Sling Load, Collapsible",
            Self::SlingLoadBladder => "Sling Load, Bladder",
            Self::SlingLoadPalletOfCrates => "Sling Load, Pallet of Crates",
            Self::SlingLoadHelicopters => "Sling Load, Helicopters",
            Self::SlingLoadHoist => "Sling Load, Hoist",
            Self::SlingLoadConcreteBlock => "Sling Load, Concrete Block",
            Self::SlingLoadTrailers => "Sling Load, Trailers",
        }
    }
}


impl Marshal for Class12SupplyCategorySlingLoads {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for Class12SupplyCategorySlingLoads {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for Class12SupplyCategorySlingLoads {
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
        let original = Class12SupplyCategorySlingLoads::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = Class12SupplyCategorySlingLoads::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = Class12SupplyCategorySlingLoads::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, Class12SupplyCategorySlingLoads::Other);
    }
}
