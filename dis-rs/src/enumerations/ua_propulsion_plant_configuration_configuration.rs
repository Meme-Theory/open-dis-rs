use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// UA Propulsion Plant Configuration-Configuration [UID 335] (SISO-REF-010 uid 335)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum UaPropulsionPlantConfigurationConfiguration {
    #[default]
    Other = 0,
    DieselElectric = 1,
    Diesel = 2,
    Battery = 3,
    TurbineReduction = 4,
    Steam = 6,
    GasTurbine = 7,
}

impl UaPropulsionPlantConfigurationConfiguration {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::DieselElectric),
            2 => Some(Self::Diesel),
            3 => Some(Self::Battery),
            4 => Some(Self::TurbineReduction),
            6 => Some(Self::Steam),
            7 => Some(Self::GasTurbine),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::DieselElectric => "Diesel/Electric",
            Self::Diesel => "Diesel",
            Self::Battery => "Battery",
            Self::TurbineReduction => "Turbine Reduction",
            Self::Steam => "Steam",
            Self::GasTurbine => "Gas Turbine",
        }
    }
}


impl Marshal for UaPropulsionPlantConfigurationConfiguration {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for UaPropulsionPlantConfigurationConfiguration {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for UaPropulsionPlantConfigurationConfiguration {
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
        let original = UaPropulsionPlantConfigurationConfiguration::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = UaPropulsionPlantConfigurationConfiguration::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = UaPropulsionPlantConfigurationConfiguration::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, UaPropulsionPlantConfigurationConfiguration::Other);
    }
}
