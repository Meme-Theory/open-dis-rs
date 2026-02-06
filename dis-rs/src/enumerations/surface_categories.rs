use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Surface Categories [UID 890] (SISO-REF-010 uid 890)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SurfaceCategories {
    #[default]
    Other = 0,
    OilPlatform = 1,
    Buoy = 2,
    Pier = 3,
    Marker = 4,
    ElectricalPowerInstallation = 7,
    Target = 8,
    Container = 9,
    Seamark = 10,
    FloatingBrdge = 11,
}

impl SurfaceCategories {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::OilPlatform),
            2 => Some(Self::Buoy),
            3 => Some(Self::Pier),
            4 => Some(Self::Marker),
            7 => Some(Self::ElectricalPowerInstallation),
            8 => Some(Self::Target),
            9 => Some(Self::Container),
            10 => Some(Self::Seamark),
            11 => Some(Self::FloatingBrdge),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::OilPlatform => "Oil Platform",
            Self::Buoy => "Buoy",
            Self::Pier => "Pier",
            Self::Marker => "Marker",
            Self::ElectricalPowerInstallation => "Electrical Power Installation",
            Self::Target => "Target",
            Self::Container => "Container",
            Self::Seamark => "Seamark",
            Self::FloatingBrdge => "Floating Brdge",
        }
    }
}


impl Marshal for SurfaceCategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SurfaceCategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for SurfaceCategories {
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
        let original = SurfaceCategories::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SurfaceCategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SurfaceCategories::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SurfaceCategories::Other);
    }
}
