use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Surface Tanker Subcategories [UID 443] (SISO-REF-010 uid 443)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformSurfaceTankerSubcategories {
    #[default]
    LiquidPetroleumGas = 1,
    ChemicalTanker = 2,
    LiquidNaturalGas = 3,
    CoastalTradingVessel = 4,
    CrudeOilTanker = 5,
    LiquidBulkTanker = 6,
    VeryLargeCrudeCarrier = 7,
    UltraLargeCrudeCarrier = 8,
    CondensateStorageTanker = 9,
}

impl PlatformSurfaceTankerSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::LiquidPetroleumGas),
            2 => Some(Self::ChemicalTanker),
            3 => Some(Self::LiquidNaturalGas),
            4 => Some(Self::CoastalTradingVessel),
            5 => Some(Self::CrudeOilTanker),
            6 => Some(Self::LiquidBulkTanker),
            7 => Some(Self::VeryLargeCrudeCarrier),
            8 => Some(Self::UltraLargeCrudeCarrier),
            9 => Some(Self::CondensateStorageTanker),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::LiquidPetroleumGas => "Liquid Petroleum Gas (LPG)Tanker",
            Self::ChemicalTanker => "Chemical Tanker",
            Self::LiquidNaturalGas => "Liquid Natural Gas (LNG) Tanker",
            Self::CoastalTradingVessel => "Coastal Trading Vessel (Coaster)",
            Self::CrudeOilTanker => "Crude Oil Tanker (up to 159,999 DWT)",
            Self::LiquidBulkTanker => "Liquid Bulk Tanker",
            Self::VeryLargeCrudeCarrier => "Very Large Crude Carrier (160,000–319,999 DWT)",
            Self::UltraLargeCrudeCarrier => "Ultra Large Crude Carrier (320,000–549,999 DWT)",
            Self::CondensateStorageTanker => "Condensate Storage Tanker",
        }
    }
}


impl Marshal for PlatformSurfaceTankerSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformSurfaceTankerSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::LiquidPetroleumGas))
    }
}

impl PduSize for PlatformSurfaceTankerSubcategories {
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
        let original = PlatformSurfaceTankerSubcategories::LiquidPetroleumGas;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = PlatformSurfaceTankerSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformSurfaceTankerSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformSurfaceTankerSubcategories::LiquidPetroleumGas);
    }
}
