use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Transmitter Waveform Type [UID 153] (SISO-REF-010 uid 153)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TransmitterWaveformType {
    #[default]
    Other = 0,
    BasicAmRadio = 1,
    BasicFmRadio = 2,
    HaveQuick = 3,
    HaveQuickIi = 4,
    Saturn = 5,
    Sincgars = 6,
    SatcomVoice = 7,
    SincgarsJammer = 8,
    EnhancedPositionLocationReportingSystem = 9,
    SituationalAwarenessDataLink = 10,
    Link11 = 11,
    Link11b = 12,
    IntraFlightDataLink = 13,
    MultifunctionalAdvancedDataLink = 14,
    Ais = 15,
    Link16 = 16,
    SatcomUplinkJammer = 17,
    GpsJammer = 18,
    GpsMeaconer = 19,
    Link22NatoImprovedL11 = 22,
}

impl TransmitterWaveformType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::BasicAmRadio),
            2 => Some(Self::BasicFmRadio),
            3 => Some(Self::HaveQuick),
            4 => Some(Self::HaveQuickIi),
            5 => Some(Self::Saturn),
            6 => Some(Self::Sincgars),
            7 => Some(Self::SatcomVoice),
            8 => Some(Self::SincgarsJammer),
            9 => Some(Self::EnhancedPositionLocationReportingSystem),
            10 => Some(Self::SituationalAwarenessDataLink),
            11 => Some(Self::Link11),
            12 => Some(Self::Link11b),
            13 => Some(Self::IntraFlightDataLink),
            14 => Some(Self::MultifunctionalAdvancedDataLink),
            15 => Some(Self::Ais),
            16 => Some(Self::Link16),
            17 => Some(Self::SatcomUplinkJammer),
            18 => Some(Self::GpsJammer),
            19 => Some(Self::GpsMeaconer),
            22 => Some(Self::Link22NatoImprovedL11),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::BasicAmRadio => "Basic AM radio",
            Self::BasicFmRadio => "Basic FM radio",
            Self::HaveQuick => "HAVE QUICK",
            Self::HaveQuickIi => "HAVE QUICK II",
            Self::Saturn => "SATURN (HAVE QUICK II A)",
            Self::Sincgars => "SINCGARS",
            Self::SatcomVoice => "SATCOM voice",
            Self::SincgarsJammer => "SINCGARS Jammer",
            Self::EnhancedPositionLocationReportingSystem => "Enhanced Position Location Reporting System (EPLRS)",
            Self::SituationalAwarenessDataLink => "Situational Awareness Data Link (SADL)",
            Self::Link11 => "Link 11",
            Self::Link11b => "Link 11B",
            Self::IntraFlightDataLink => "Intra-Flight Data Link (IFDL)",
            Self::MultifunctionalAdvancedDataLink => "Multifunctional Advanced Data Link (MADL)",
            Self::Ais => "AIS",
            Self::Link16 => "Link 16",
            Self::SatcomUplinkJammer => "SATCOM Uplink Jammer",
            Self::GpsJammer => "GPS Jammer",
            Self::GpsMeaconer => "GPS Meaconer",
            Self::Link22NatoImprovedL11 => "Link 22 NATO Improved L-11 (NILE)",
        }
    }
}


impl Marshal for TransmitterWaveformType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TransmitterWaveformType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for TransmitterWaveformType {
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
        let original = TransmitterWaveformType::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TransmitterWaveformType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TransmitterWaveformType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TransmitterWaveformType::Other);
    }
}
