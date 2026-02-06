use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Format Type [UID 363] (SISO-REF-010 uid 363)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FormatType {
    #[default]
    NoData = 0,
    IdentityFormat = 4,
    SurfaceFormat5MeterRnp = 5,
    SurfaceFormat100MeterRnp = 6,
    AirborneFormat5MeterRnp25FootBarometricAltitude = 7,
    AirborneFormat100MeterRnp25FootBarometricAltitude = 8,
    AirborneFormat025NmiRnp25FootBarometricAltitude = 9,
    AirborneFormat10NmiRnp25FootBarometricAltitude = 10,
    AirborneFormat5MeterRnp100FootBarometricAltitude = 11,
    AirborneFormat100MeterRnp100FootBarometricAltitude = 12,
    AirborneFormat025NmiRnp100FootBarometricAltitude = 13,
    AirborneFormat10NmiRnp100FootBarometricAltitude = 14,
    AirborneFormat5MeterRnpGpsHeight = 15,
    AirborneFormat100MeterRnpGpsHeight = 16,
}

impl FormatType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoData),
            4 => Some(Self::IdentityFormat),
            5 => Some(Self::SurfaceFormat5MeterRnp),
            6 => Some(Self::SurfaceFormat100MeterRnp),
            7 => Some(Self::AirborneFormat5MeterRnp25FootBarometricAltitude),
            8 => Some(Self::AirborneFormat100MeterRnp25FootBarometricAltitude),
            9 => Some(Self::AirborneFormat025NmiRnp25FootBarometricAltitude),
            10 => Some(Self::AirborneFormat10NmiRnp25FootBarometricAltitude),
            11 => Some(Self::AirborneFormat5MeterRnp100FootBarometricAltitude),
            12 => Some(Self::AirborneFormat100MeterRnp100FootBarometricAltitude),
            13 => Some(Self::AirborneFormat025NmiRnp100FootBarometricAltitude),
            14 => Some(Self::AirborneFormat10NmiRnp100FootBarometricAltitude),
            15 => Some(Self::AirborneFormat5MeterRnpGpsHeight),
            16 => Some(Self::AirborneFormat100MeterRnpGpsHeight),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoData => "No Data",
            Self::IdentityFormat => "Identity Format",
            Self::SurfaceFormat5MeterRnp => "Surface Format, 5 meter RNP",
            Self::SurfaceFormat100MeterRnp => "Surface Format, 100 meter RNP",
            Self::AirborneFormat5MeterRnp25FootBarometricAltitude => "Airborne Format, 5 meter RNP, 25-foot Barometric Altitude",
            Self::AirborneFormat100MeterRnp25FootBarometricAltitude => "Airborne Format, 100 meter RNP, 25-foot Barometric Altitude",
            Self::AirborneFormat025NmiRnp25FootBarometricAltitude => "Airborne Format, 0.25 nmi RNP, 25-foot Barometric Altitude",
            Self::AirborneFormat10NmiRnp25FootBarometricAltitude => "Airborne Format, 1.0 nmi RNP, 25-foot Barometric Altitude",
            Self::AirborneFormat5MeterRnp100FootBarometricAltitude => "Airborne Format, 5 meter RNP, 100-foot Barometric Altitude",
            Self::AirborneFormat100MeterRnp100FootBarometricAltitude => "Airborne Format, 100 meter RNP, 100-foot Barometric Altitude",
            Self::AirborneFormat025NmiRnp100FootBarometricAltitude => "Airborne Format, 0.25 nmi RNP, 100-foot Barometric Altitude",
            Self::AirborneFormat10NmiRnp100FootBarometricAltitude => "Airborne Format, 1.0 nmi RNP, 100-foot Barometric Altitude",
            Self::AirborneFormat5MeterRnpGpsHeight => "Airborne Format, 5 meter RNP, GPS Height",
            Self::AirborneFormat100MeterRnpGpsHeight => "Airborne Format, 100 meter RNP, GPS Height",
        }
    }
}


impl Marshal for FormatType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for FormatType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoData))
    }
}

impl PduSize for FormatType {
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
        let original = FormatType::NoData;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = FormatType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = FormatType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, FormatType::NoData);
    }
}
