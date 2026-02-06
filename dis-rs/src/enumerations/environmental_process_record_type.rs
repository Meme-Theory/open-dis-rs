use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Environmental Process-Record Type [UID 250] (SISO-REF-010 uid 250)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EnvironmentalProcessRecordType(pub u32);

#[allow(non_upper_case_globals)]
impl EnvironmentalProcessRecordType {
    pub const CombicState: Self = Self(256);
    pub const FlareState: Self = Self(259);
    pub const BoundingSphereRecord: Self = Self(65536);
    pub const UniformGeometryRecord: Self = Self(327680);
    pub const PointRecord1: Self = Self(655360);
    pub const LineRecord1: Self = Self(786432);
    pub const SphereRecord1: Self = Self(851968);
    pub const EllipsoidRecord1: Self = Self(1048576);
    pub const ConeRecord1: Self = Self(3145728);
    pub const RectangularVolumeRecord1: Self = Self(5242880);
    pub const RectangularVolumeRecord3: Self = Self(83886080);
    pub const PointRecord2: Self = Self(167772160);
    pub const LineRecord2: Self = Self(201326592);
    pub const SphereRecord2: Self = Self(218103808);
    pub const EllipsoidRecord2: Self = Self(268435456);
    pub const ConeRecord2: Self = Self(805306368);
    pub const RectangularVolumeRecord2: Self = Self(1342177280);
    pub const GaussianPlumeRecord: Self = Self(1610612736);
    pub const GaussianPuffRecord: Self = Self(1879048192);

    pub fn description(self) -> &'static str {
        match self.0 {
            256 => "COMBIC State",
            259 => "Flare State",
            65536 => "Bounding Sphere Record",
            327680 => "Uniform Geometry Record",
            655360 => "Point Record 1",
            786432 => "Line Record 1",
            851968 => "Sphere Record 1",
            1048576 => "Ellipsoid Record 1",
            3145728 => "Cone Record 1",
            5242880 => "Rectangular Volume Record 1",
            83886080 => "Rectangular Volume Record 3",
            167772160 => "Point Record 2",
            201326592 => "Line Record 2",
            218103808 => "Sphere Record 2",
            268435456 => "Ellipsoid Record 2",
            805306368 => "Cone Record 2",
            1342177280 => "Rectangular Volume Record 2",
            1610612736 => "Gaussian Plume Record",
            1879048192 => "Gaussian Puff Record",
            _ => "Unknown",
        }
    }
}

impl Marshal for EnvironmentalProcessRecordType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.0.to_be_bytes())
    }
}

impl Unmarshal for EnvironmentalProcessRecordType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 4];
        r.read_exact(&mut buf)?;
        Ok(Self(u32::from_be_bytes(buf)))
    }
}

impl PduSize for EnvironmentalProcessRecordType {
    fn marshalled_size(&self) -> usize {
        4
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = EnvironmentalProcessRecordType::CombicState;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 4);
        let decoded = EnvironmentalProcessRecordType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_value_preserved() {
        let original = EnvironmentalProcessRecordType(999999);
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        let decoded = EnvironmentalProcessRecordType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
        assert_eq!(decoded.description(), "Unknown");
    }
}
