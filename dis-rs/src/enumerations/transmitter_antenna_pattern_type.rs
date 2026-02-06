use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Transmitter-Antenna Pattern Type [UID 167] (SISO-REF-010 uid 167)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TransmitterAntennaPatternType {
    #[default]
    Isotropic = 0,
    Beam = 1,
    SphericalHarmonic = 2,
    TransmitterRadiationVolume = 4,
    BeamAndTransmitterRadiationVolume = 5,
    Omnidirectional = 6,
}

impl TransmitterAntennaPatternType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Isotropic),
            1 => Some(Self::Beam),
            2 => Some(Self::SphericalHarmonic),
            4 => Some(Self::TransmitterRadiationVolume),
            5 => Some(Self::BeamAndTransmitterRadiationVolume),
            6 => Some(Self::Omnidirectional),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Isotropic => "Isotropic (Spherical Radiation Pattern)",
            Self::Beam => "Beam",
            Self::SphericalHarmonic => "Spherical harmonic",
            Self::TransmitterRadiationVolume => "Transmitter Radiation Volume",
            Self::BeamAndTransmitterRadiationVolume => "Beam and Transmitter Radiation Volume",
            Self::Omnidirectional => "Omnidirectional (Toroidal Radiation Pattern)",
        }
    }
}


impl Marshal for TransmitterAntennaPatternType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TransmitterAntennaPatternType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Isotropic))
    }
}

impl PduSize for TransmitterAntennaPatternType {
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
        let original = TransmitterAntennaPatternType::Isotropic;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TransmitterAntennaPatternType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TransmitterAntennaPatternType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TransmitterAntennaPatternType::Isotropic);
    }
}
