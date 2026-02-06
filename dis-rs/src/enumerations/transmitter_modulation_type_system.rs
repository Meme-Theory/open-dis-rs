use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Transmitter-Modulation Type System [UID 163] (SISO-REF-010 uid 163)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TransmitterModulationTypeSystem {
    #[default]
    Other = 0,
    GenericRadioOrSimpleIntercom = 1,
    HaveQuickI = 2,
    HaveQuickIi = 3,
    Saturn = 4,
    Sincgars = 5,
    CcttSincgars = 6,
    Eplrs = 7,
    JtidsMids = 8,
    Link11 = 9,
    Link11b = 10,
    LBandSatcom = 11,
    EnhancedSincgars73 = 12,
    NavigationAid = 13,
    Muos = 14,
}

impl TransmitterModulationTypeSystem {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::GenericRadioOrSimpleIntercom),
            2 => Some(Self::HaveQuickI),
            3 => Some(Self::HaveQuickIi),
            4 => Some(Self::Saturn),
            5 => Some(Self::Sincgars),
            6 => Some(Self::CcttSincgars),
            7 => Some(Self::Eplrs),
            8 => Some(Self::JtidsMids),
            9 => Some(Self::Link11),
            10 => Some(Self::Link11b),
            11 => Some(Self::LBandSatcom),
            12 => Some(Self::EnhancedSincgars73),
            13 => Some(Self::NavigationAid),
            14 => Some(Self::Muos),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::GenericRadioOrSimpleIntercom => "Generic Radio or Simple Intercom",
            Self::HaveQuickI => "HAVE QUICK I",
            Self::HaveQuickIi => "HAVE QUICK II",
            Self::Saturn => "SATURN",
            Self::Sincgars => "SINCGARS",
            Self::CcttSincgars => "CCTT SINCGARS",
            Self::Eplrs => "EPLRS (Enhanced Position Location Reporting System)",
            Self::JtidsMids => "JTIDS/MIDS",
            Self::Link11 => "Link 11",
            Self::Link11b => "Link 11B",
            Self::LBandSatcom => "L-Band SATCOM",
            Self::EnhancedSincgars73 => "Enhanced SINCGARS 7.3",
            Self::NavigationAid => "Navigation Aid",
            Self::Muos => "MUOS",
        }
    }
}


impl Marshal for TransmitterModulationTypeSystem {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TransmitterModulationTypeSystem {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for TransmitterModulationTypeSystem {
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
        let original = TransmitterModulationTypeSystem::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TransmitterModulationTypeSystem::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TransmitterModulationTypeSystem::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TransmitterModulationTypeSystem::Other);
    }
}
