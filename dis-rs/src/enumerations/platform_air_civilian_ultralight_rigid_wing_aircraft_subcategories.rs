use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Air Civilian Ultralight Rigid Wing Aircraft Subcategories [UID 275] (SISO-REF-010 uid 275)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformAirCivilianUltralightRigidWingAircraftSubcategories {
    #[default]
    WeightShiftControl = 1,
    ControlSurface = 2,
}

impl PlatformAirCivilianUltralightRigidWingAircraftSubcategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::WeightShiftControl),
            2 => Some(Self::ControlSurface),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::WeightShiftControl => "Weight-shift control",
            Self::ControlSurface => "Control surface (elevator, rudder, aileron) control",
        }
    }
}


impl Marshal for PlatformAirCivilianUltralightRigidWingAircraftSubcategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformAirCivilianUltralightRigidWingAircraftSubcategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::WeightShiftControl))
    }
}

impl PduSize for PlatformAirCivilianUltralightRigidWingAircraftSubcategories {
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
        let original = PlatformAirCivilianUltralightRigidWingAircraftSubcategories::WeightShiftControl;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = PlatformAirCivilianUltralightRigidWingAircraftSubcategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformAirCivilianUltralightRigidWingAircraftSubcategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformAirCivilianUltralightRigidWingAircraftSubcategories::WeightShiftControl);
    }
}
