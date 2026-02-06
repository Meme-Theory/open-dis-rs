use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Platform-Subsurface Category [UID 12] (SISO-REF-010 uid 12)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlatformSubsurfaceCategory {
    #[default]
    Other = 0,
    Ssbn = 1,
    Ssgn = 2,
    Ssn = 3,
    Ssg = 4,
    Ss = 5,
    Ssan = 6,
    Ssa = 7,
    UnmannedUnderwaterVehicle = 8,
    Ssb = 9,
    Ssc = 10,
    Ssp = 11,
    Ssm = 12,
    Ssnr = 13,
    Sst = 14,
    Agss = 15,
    SemiSubmersibleBoats = 16,
    CivilianSubmarines = 80,
    CivilianSubmersibles = 81,
    CivilianSemiSubmersibleBoats = 82,
}

impl PlatformSubsurfaceCategory {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Ssbn),
            2 => Some(Self::Ssgn),
            3 => Some(Self::Ssn),
            4 => Some(Self::Ssg),
            5 => Some(Self::Ss),
            6 => Some(Self::Ssan),
            7 => Some(Self::Ssa),
            8 => Some(Self::UnmannedUnderwaterVehicle),
            9 => Some(Self::Ssb),
            10 => Some(Self::Ssc),
            11 => Some(Self::Ssp),
            12 => Some(Self::Ssm),
            13 => Some(Self::Ssnr),
            14 => Some(Self::Sst),
            15 => Some(Self::Agss),
            16 => Some(Self::SemiSubmersibleBoats),
            80 => Some(Self::CivilianSubmarines),
            81 => Some(Self::CivilianSubmersibles),
            82 => Some(Self::CivilianSemiSubmersibleBoats),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Ssbn => "SSBN (Nuclear Ballistic Missile)",
            Self::Ssgn => "SSGN (Nuclear Guided Missile)",
            Self::Ssn => "SSN (Nuclear Attack - Torpedo)",
            Self::Ssg => "SSG (Conventional Guided Missile)",
            Self::Ss => "SS (Conventional Attack - Torpedo, Patrol)",
            Self::Ssan => "SSAN (Nuclear Auxiliary)",
            Self::Ssa => "SSA (Conventional Auxiliary)",
            Self::UnmannedUnderwaterVehicle => "Unmanned Underwater Vehicle (UUV)",
            Self::Ssb => "SSB (Submarine Ballistic, Ballistic Missile Submarine)",
            Self::Ssc => "SSC (Coastal Submarine, over 150 tons)",
            Self::Ssp => "SSP (Attack Submarine - Diesel Air-Independent Propulsion)",
            Self::Ssm => "SSM (Midget Submarine, under 150 tons)",
            Self::Ssnr => "SSNR (Special Attack Submarine)",
            Self::Sst => "SST (Training Submarine)",
            Self::Agss => "AGSS (Auxiliary Submarine)",
            Self::SemiSubmersibleBoats => "Semi-Submersible Boats",
            Self::CivilianSubmarines => "Civilian Submarines",
            Self::CivilianSubmersibles => "Civilian Submersibles",
            Self::CivilianSemiSubmersibleBoats => "Civilian Semi-Submersible Boats",
        }
    }
}


impl Marshal for PlatformSubsurfaceCategory {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PlatformSubsurfaceCategory {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PlatformSubsurfaceCategory {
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
        let original = PlatformSubsurfaceCategory::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PlatformSubsurfaceCategory::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PlatformSubsurfaceCategory::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PlatformSubsurfaceCategory::Other);
    }
}
