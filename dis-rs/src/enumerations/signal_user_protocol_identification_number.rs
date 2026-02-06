use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Signal-User Protocol Identification Number [UID 177] (SISO-REF-010 uid 177)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SignalUserProtocolIdentificationNumber(pub u16);

#[allow(non_upper_case_globals)]
impl SignalUserProtocolIdentificationNumber {
    pub const Ccsil: Self = Self(1);
    pub const A2atdSincgarsErf: Self = Self(5);
    pub const A2atdCac2: Self = Self(6);
    pub const BattleCommand: Self = Self(20);
    pub const AfiwcIadsTrackReport: Self = Self(30);
    pub const AfiwcIadsCommC2Message: Self = Self(31);
    pub const AfiwcIadsGroundControlInterceptor: Self = Self(32);
    pub const AfiwcVoiceTextMessage: Self = Self(35);
    pub const ModSafTextRadio: Self = Self(177);
    pub const CcttSincgarsErfLockout: Self = Self(200);
    pub const CcttSincgarsErfHopset: Self = Self(201);
    pub const CcttSincgarsOtar: Self = Self(202);
    pub const CcttSincgarsData: Self = Self(203);
    pub const ModSafFwaForwardAirController: Self = Self(546);
    pub const ModSafThreatAdaC3: Self = Self(832);
    pub const F16MtcAfapdProtocol: Self = Self(1000);
    pub const F16MtcIdlProtocol: Self = Self(1100);
    pub const AutomaticIdentificationSystem: Self = Self(1371);
    pub const ModSafArtilleryFireControl: Self = Self(4570);
    pub const Agts: Self = Self(5361);
    pub const Gc3: Self = Self(6000);
    pub const WncpData: Self = Self(6010);
    pub const SpokenTextMessage: Self = Self(6020);
    pub const LongbowIdmMessage: Self = Self(6661);
    pub const ComancheIdmMessage: Self = Self(6662);
    pub const LongbowAirborneTacfireMessage: Self = Self(6663);
    pub const LongbowGroundTacfireMessage: Self = Self(6664);
    pub const LongbowAfapdMessage: Self = Self(6665);
    pub const LongbowErfMessage: Self = Self(6666);
    pub const VmfIdm: Self = Self(7000);
    pub const CsarRadioSurvivorMessage: Self = Self(7010);
    pub const CsarRadioInterrogatorMessage: Self = Self(7020);
    pub const ImageFileTransferMessage: Self = Self(7030);
    pub const GeotagDataMessage: Self = Self(7040);
    pub const TacticalVideoRegenerationData: Self = Self(7050);
    pub const CallMessage: Self = Self(8000);

    pub fn description(self) -> &'static str {
        match self.0 {
            1 => "CCSIL",
            5 => "A2ATD SINCGARS ERF",
            6 => "A2ATD CAC2",
            20 => "Battle Command",
            30 => "AFIWC IADS Track Report",
            31 => "AFIWC IADS Comm C2 Message",
            32 => "AFIWC IADS Ground Control Interceptor (GCI) Command",
            35 => "AFIWC Voice Text Message",
            177 => "ModSAF Text Radio",
            200 => "CCTT SINCGARS ERF-LOCKOUT",
            201 => "CCTT SINCGARS ERF-HOPSET",
            202 => "CCTT SINCGARS OTAR",
            203 => "CCTT SINCGARS DATA",
            546 => "ModSAF FWA Forward Air Controller",
            832 => "ModSAF Threat ADA C3",
            1000 => "F-16 MTC AFAPD Protocol",
            1100 => "F-16 MTC IDL Protocol",
            1371 => "Automatic Identification System (AIS)",
            4570 => "ModSAF Artillery Fire Control",
            5361 => "AGTS",
            6000 => "GC3",
            6010 => "WNCP data",
            6020 => "Spoken text message",
            6661 => "Longbow IDM message",
            6662 => "Comanche IDM message",
            6663 => "Longbow Airborne TACFIRE Message",
            6664 => "Longbow Ground TACFIRE Message",
            6665 => "Longbow AFAPD Message",
            6666 => "Longbow ERF message",
            7000 => "VMF IDM",
            7010 => "CSAR Radio Survivor Message",
            7020 => "CSAR Radio Interrogator Message",
            7030 => "Image File Transfer Message",
            7040 => "Geotag Data Message",
            7050 => "Tactical Video Regeneration Data",
            8000 => "Call Message",
            _ => "Unknown",
        }
    }
}

impl Marshal for SignalUserProtocolIdentificationNumber {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.0.to_be_bytes())
    }
}

impl Unmarshal for SignalUserProtocolIdentificationNumber {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 2];
        r.read_exact(&mut buf)?;
        Ok(Self(u16::from_be_bytes(buf)))
    }
}

impl PduSize for SignalUserProtocolIdentificationNumber {
    fn marshalled_size(&self) -> usize {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = SignalUserProtocolIdentificationNumber::Ccsil;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 2);
        let decoded = SignalUserProtocolIdentificationNumber::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_value_preserved() {
        let original = SignalUserProtocolIdentificationNumber(9999);
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        let decoded = SignalUserProtocolIdentificationNumber::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
        assert_eq!(decoded.description(), "Unknown");
    }
}
