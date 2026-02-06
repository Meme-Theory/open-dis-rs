use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Land-Recreational Subcategories [UID 437] (SISO-REF-010 uid 437)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformLandRecreationalSubcategories {
    #[default]
    Other = 0,
    Atv2x4 = 1,
    Atv4x4 = 2,
    Atv6x6 = 3,
    Atv3Wheeled = 4,
    ToyOther = 5,
    ToyCar = 6,
    ToyAtv = 7,
    GolfCart = 8,
    Snowmobile = 9,
    RecreationalVehicle = 10,
    RecreationalVehicleTypeAMotorhome = 11,
    RecreationalVehicleTypeBMotorhome = 12,
    RecreationalVehicleTypeCMotorhome = 13,
    ConversionVan = 14,
}

impl PlatformLandRecreationalSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Atv2x4),
            2 => Some(Self::Atv4x4),
            3 => Some(Self::Atv6x6),
            4 => Some(Self::Atv3Wheeled),
            5 => Some(Self::ToyOther),
            6 => Some(Self::ToyCar),
            7 => Some(Self::ToyAtv),
            8 => Some(Self::GolfCart),
            9 => Some(Self::Snowmobile),
            10 => Some(Self::RecreationalVehicle),
            11 => Some(Self::RecreationalVehicleTypeAMotorhome),
            12 => Some(Self::RecreationalVehicleTypeBMotorhome),
            13 => Some(Self::RecreationalVehicleTypeCMotorhome),
            14 => Some(Self::ConversionVan),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Atv2x4 => "ATV, 2X4",
            Self::Atv4x4 => "ATV, 4X4",
            Self::Atv6x6 => "ATV, 6X6",
            Self::Atv3Wheeled => "ATV, 3-wheeled",
            Self::ToyOther => "Toy, Other",
            Self::ToyCar => "Toy, Car",
            Self::ToyAtv => "Toy, ATV",
            Self::GolfCart => "Golf Cart",
            Self::Snowmobile => "Snowmobile",
            Self::RecreationalVehicle => "Recreational Vehicle",
            Self::RecreationalVehicleTypeAMotorhome => "Recreational Vehicle, Type A Motorhome",
            Self::RecreationalVehicleTypeBMotorhome => "Recreational Vehicle, Type B Motorhome",
            Self::RecreationalVehicleTypeCMotorhome => "Recreational Vehicle, Type C Motorhome",
            Self::ConversionVan => "Conversion Van",
        }
    }
}


impl Marshal for PlatformLandRecreationalSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformLandRecreationalSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformLandRecreationalSubcategories {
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
        let original = PlatformLandRecreationalSubcategories::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformLandRecreationalSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformLandRecreationalSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformLandRecreationalSubcategories::Other);
    }
}
