use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Supply-Fuel Type [UID 413] (SISO-REF-010 uid 413)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SupplyFuelType {
    #[default]
    Other = 0,
    Gasoline = 1,
    DieselFuel = 2,
    Jp4 = 3,
    FuelOil = 4,
    Jp8 = 5,
    FogOil = 6,
    MultiSpectralFogOil = 7,
    Jp5 = 8,
    Jpts = 9,
    Ts1Russia = 10,
}

impl SupplyFuelType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Gasoline),
            2 => Some(Self::DieselFuel),
            3 => Some(Self::Jp4),
            4 => Some(Self::FuelOil),
            5 => Some(Self::Jp8),
            6 => Some(Self::FogOil),
            7 => Some(Self::MultiSpectralFogOil),
            8 => Some(Self::Jp5),
            9 => Some(Self::Jpts),
            10 => Some(Self::Ts1Russia),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Gasoline => "Gasoline",
            Self::DieselFuel => "Diesel Fuel (F-54/DF-2)",
            Self::Jp4 => "JP-4 (F-40/JET B)",
            Self::FuelOil => "Fuel Oil",
            Self::Jp8 => "JP-8 (F-34/JET A-1)",
            Self::FogOil => "Fog Oil",
            Self::MultiSpectralFogOil => "Multi-Spectral Fog Oil",
            Self::Jp5 => "JP-5 (F-44/JET A)",
            Self::Jpts => "JPTS",
            Self::Ts1Russia => "TS-1 (Russia (RUS))",
        }
    }
}


impl Marshal for SupplyFuelType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SupplyFuelType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for SupplyFuelType {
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
        let original = SupplyFuelType::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SupplyFuelType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SupplyFuelType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SupplyFuelType::Other);
    }
}
