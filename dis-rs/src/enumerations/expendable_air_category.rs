use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Expendable-Air Category [UID 25] (SISO-REF-010 uid 25)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ExpendableAirCategory {
    #[default]
    Other = 0,
    Chaff = 1,
    Flare = 2,
    CombinedChaffAndFlare = 3,
    ActiveEmitter = 4,
    PassiveDecoy = 5,
    WingedDecoy = 6,
    SignalIlluminationFlare = 7,
    SmokeGenerator = 8,
    CombinedFlareAndSmokeGenerator = 12,
    SarNightLight = 13,
    SarBuoy = 14,
}

impl ExpendableAirCategory {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Chaff),
            2 => Some(Self::Flare),
            3 => Some(Self::CombinedChaffAndFlare),
            4 => Some(Self::ActiveEmitter),
            5 => Some(Self::PassiveDecoy),
            6 => Some(Self::WingedDecoy),
            7 => Some(Self::SignalIlluminationFlare),
            8 => Some(Self::SmokeGenerator),
            12 => Some(Self::CombinedFlareAndSmokeGenerator),
            13 => Some(Self::SarNightLight),
            14 => Some(Self::SarBuoy),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Chaff => "Chaff",
            Self::Flare => "Flare",
            Self::CombinedChaffAndFlare => "Combined Chaff and Flare",
            Self::ActiveEmitter => "Active Emitter",
            Self::PassiveDecoy => "Passive Decoy",
            Self::WingedDecoy => "Winged Decoy",
            Self::SignalIlluminationFlare => "Signal/Illumination Flare",
            Self::SmokeGenerator => "Smoke Generator",
            Self::CombinedFlareAndSmokeGenerator => "Combined Flare and Smoke Generator",
            Self::SarNightLight => "SAR Night Light (SRNL)",
            Self::SarBuoy => "SAR Buoy",
        }
    }
}


impl Marshal for ExpendableAirCategory {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ExpendableAirCategory {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for ExpendableAirCategory {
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
        let original = ExpendableAirCategory::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ExpendableAirCategory::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ExpendableAirCategory::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ExpendableAirCategory::Other);
    }
}
