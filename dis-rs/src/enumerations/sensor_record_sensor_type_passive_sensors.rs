use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Sensor Record-Sensor Type-Passive Sensors [UID 326] (SISO-REF-010 uid 326)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SensorRecordSensorTypePassiveSensors(pub u16);

#[allow(non_upper_case_globals)]
impl SensorRecordSensorTypePassiveSensors {
    pub const Alr400: Self = Self(60000);
    pub const AnAar47: Self = Self(60001);
    pub const AnAar50: Self = Self(60002);
    pub const AnAar54: Self = Self(60003);
    pub const AnAar56: Self = Self(60004);
    pub const AnAar57: Self = Self(60005);
    pub const AnAlq142: Self = Self(60006);
    pub const AnAlr45: Self = Self(60007);
    pub const AnAlr46: Self = Self(60008);
    pub const AnAlr56: Self = Self(60009);
    pub const AnAlr59: Self = Self(60010);
    pub const AnAlr64: Self = Self(60011);
    pub const AnAlr66: Self = Self(60012);
    pub const AnAlr67: Self = Self(60013);
    pub const AnAlr69: Self = Self(60014);
    pub const AnAlr73: Self = Self(60015);
    pub const AnAlr76: Self = Self(60016);
    pub const AnAlr91: Self = Self(60017);
    pub const AnAlr93: Self = Self(60018);
    pub const AnAlr94: Self = Self(60019);
    pub const AnAlr801: Self = Self(60020);
    pub const AnApr39: Self = Self(60021);
    pub const AnAyr2: Self = Self(60022);
    pub const Ari18223: Self = Self(60023);
    pub const Bow21: Self = Self(60024);
    pub const ChaparralIrst: Self = Self(60025);
    pub const Kj200: Self = Self(60032);
    pub const Kj8602: Self = Self(60033);
    pub const L150Pastel: Self = Self(60034);
    pub const Serval: Self = Self(60035);
    pub const Sherloc: Self = Self(60036);
    pub const Sherlocvf: Self = Self(60037);
    pub const Sirena2: Self = Self(60038);
    pub const Sirena3: Self = Self(60039);
    pub const Sirena3m: Self = Self(60040);
    pub const SkyGuardian: Self = Self(60041);
    pub const Spo15: Self = Self(60042);
    pub const Sps200: Self = Self(60043);
    pub const Tarang: Self = Self(60044);
    pub const AnAaq29a: Self = Self(60045);
    pub const _101ksUMaw: Self = Self(60046);
    pub const AnAaq13LantirnFlir: Self = Self(60049);
    pub const AnAlr74: Self = Self(60050);
    pub const AnAlr90: Self = Self(60051);
    pub const AnApr48: Self = Self(60052);
    pub const Elt156x: Self = Self(60053);
    pub const _101ksV: Self = Self(60054);
    pub const Tp23ml: Self = Self(60055);
    pub const L136Mak: Self = Self(60060);
    pub const TornadoRwr: Self = Self(60066);
    pub const Toes521Flir: Self = Self(60067);
    pub const AnAsq213: Self = Self(60071);
    pub const Agm88: Self = Self(60072);

    pub fn description(self) -> &'static str {
        match self.0 {
            60000 => "ALR-400",
            60001 => "AN/AAR-47",
            60002 => "AN/AAR-50",
            60003 => "AN/AAR-54",
            60004 => "AN/AAR-56",
            60005 => "AN/AAR-57",
            60006 => "AN/ALQ-142",
            60007 => "AN/ALR-45",
            60008 => "AN/ALR-46",
            60009 => "AN/ALR-56",
            60010 => "AN/ALR-59",
            60011 => "AN/ALR-64",
            60012 => "AN/ALR-66",
            60013 => "AN/ALR-67",
            60014 => "AN/ALR-69",
            60015 => "AN/ALR-73",
            60016 => "AN/ALR-76",
            60017 => "AN/ALR-91",
            60018 => "AN/ALR-93",
            60019 => "AN/ALR-94",
            60020 => "AN/ALR-801",
            60021 => "AN/APR-39",
            60022 => "AN/AYR-2",
            60023 => "ARI 18223",
            60024 => "BOW-21",
            60025 => "Chaparral IRST",
            60032 => "KJ-200",
            60033 => "KJ-8602",
            60034 => "L-150 Pastel",
            60035 => "Serval",
            60036 => "Sherloc",
            60037 => "Sherlocvf",
            60038 => "Sirena-2",
            60039 => "Sirena-3",
            60040 => "Sirena-3M",
            60041 => "Sky Guardian",
            60042 => "SPO-15",
            60043 => "SPS-200",
            60044 => "Tarang",
            60045 => "AN/AAQ-29A",
            60046 => "101KS-U MAW",
            60049 => "AN/AAQ-13 LANTIRN FLIR",
            60050 => "AN/ALR-74",
            60051 => "AN/ALR-90",
            60052 => "AN/APR-48",
            60053 => "ELT-156X(V)",
            60054 => "101KS-V",
            60055 => "TP-23ML",
            60060 => "L-136 Mak",
            60066 => "Tornado RWR",
            60067 => "TOES-521 FLIR",
            60071 => "AN/ASQ-213",
            60072 => "AGM-88",
            _ => "Unknown",
        }
    }
}

impl Marshal for SensorRecordSensorTypePassiveSensors {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.0.to_be_bytes())
    }
}

impl Unmarshal for SensorRecordSensorTypePassiveSensors {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 2];
        r.read_exact(&mut buf)?;
        Ok(Self(u16::from_be_bytes(buf)))
    }
}

impl PduSize for SensorRecordSensorTypePassiveSensors {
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
        let original = SensorRecordSensorTypePassiveSensors::Alr400;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 2);
        let decoded = SensorRecordSensorTypePassiveSensors::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_value_preserved() {
        let original = SensorRecordSensorTypePassiveSensors(9999);
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        let decoded = SensorRecordSensorTypePassiveSensors::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
        assert_eq!(decoded.description(), "Unknown");
    }
}
