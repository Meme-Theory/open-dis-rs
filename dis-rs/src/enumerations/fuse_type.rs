use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Munition Descriptor-Fuse [UID 61] (SISO-REF-010 uid 61)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FuseType(pub u16);

#[allow(non_upper_case_globals)]
impl FuseType {
    pub const Other: Self = Self(0);
    pub const IntelligentInfluence: Self = Self(10);
    pub const Sensor: Self = Self(20);
    pub const SelfDestruct: Self = Self(30);
    pub const UltraQuick: Self = Self(40);
    pub const Body: Self = Self(50);
    pub const DeepIntrusion: Self = Self(60);
    pub const Multifunction: Self = Self(100);
    pub const PointDetonation: Self = Self(200);
    pub const BaseDetonation: Self = Self(300);
    pub const Contact: Self = Self(1000);
    pub const ContactInstant: Self = Self(1100);
    pub const ContactDelayed: Self = Self(1200);
    pub const ContactDelayed10MsDelay: Self = Self(1201);
    pub const ContactDelayed20MsDelay: Self = Self(1202);
    pub const ContactDelayed50MsDelay: Self = Self(1205);
    pub const ContactDelayed60MsDelay: Self = Self(1206);
    pub const ContactDelayed100MsDelay: Self = Self(1210);
    pub const ContactDelayed125MsDelay: Self = Self(1212);
    pub const ContactDelayed250MsDelay: Self = Self(1225);
    pub const ContactDelayed5MsDelay: Self = Self(1250);
    pub const ContactDelayed15MsDelay: Self = Self(1251);
    pub const ContactDelayed25MsDelay: Self = Self(1252);
    pub const ContactDelayed30MsDelay: Self = Self(1253);
    pub const ContactDelayed35MsDelay: Self = Self(1254);
    pub const ContactDelayed40MsDelay: Self = Self(1255);
    pub const ContactDelayed45MsDelay: Self = Self(1256);
    pub const ContactDelayed90MsDelay: Self = Self(1257);
    pub const ContactDelayed120MsDelay: Self = Self(1258);
    pub const ContactDelayed180MsDelay: Self = Self(1259);
    pub const ContactDelayed240MsDelay: Self = Self(1260);
    pub const ContactElectronic: Self = Self(1300);
    pub const ContactGraze: Self = Self(1400);
    pub const ContactCrush: Self = Self(1500);
    pub const ContactHydrostatic: Self = Self(1600);
    pub const ContactMechanical: Self = Self(1700);
    pub const ContactChemical: Self = Self(1800);
    pub const ContactPiezoelectric: Self = Self(1900);
    pub const ContactPointInitiating: Self = Self(1910);
    pub const ContactPointInitiatingBaseDetonating: Self = Self(1920);
    pub const ContactBaseDetonating: Self = Self(1930);
    pub const ContactBallisticCapAndBase: Self = Self(1940);
    pub const ContactBase: Self = Self(1950);
    pub const ContactNose: Self = Self(1960);
    pub const ContactFittedInStandoffProbe: Self = Self(1970);
    pub const ContactNonAligned: Self = Self(1980);
    pub const Timed: Self = Self(2000);
    pub const TimedProgrammable: Self = Self(2100);
    pub const TimedBurnout: Self = Self(2200);
    pub const TimedPyrotechnic: Self = Self(2300);
    pub const TimedElectronic: Self = Self(2400);
    pub const TimedBaseDelay: Self = Self(2500);
    pub const TimedReinforcedNoseImpactDelay: Self = Self(2600);
    pub const TimedShortDelayImpact: Self = Self(2700);
    pub const TimedShortDelayImpact10MsDelay: Self = Self(2701);
    pub const TimedShortDelayImpact20MsDelay: Self = Self(2702);
    pub const TimedShortDelayImpact50MsDelay: Self = Self(2705);
    pub const TimedShortDelayImpact60MsDelay: Self = Self(2706);
    pub const TimedShortDelayImpact100MsDelay: Self = Self(2710);
    pub const TimedShortDelayImpact125MsDelay: Self = Self(2712);
    pub const TimedShortDelayImpact250MsDelay: Self = Self(2725);
    pub const TimedNoseMountedVariableDelay: Self = Self(2800);
    pub const TimedLongDelaySide: Self = Self(2900);
    pub const TimedSelectableDelay: Self = Self(2910);
    pub const TimedImpact: Self = Self(2920);
    pub const TimedSequence: Self = Self(2930);
    pub const Proximity: Self = Self(3000);
    pub const ProximityActiveLaser: Self = Self(3100);
    pub const ProximityMagnetic: Self = Self(3200);
    pub const ProximityActiveRadar: Self = Self(3300);
    pub const ProximityRadioFrequency: Self = Self(3400);
    pub const ProximityProgrammable: Self = Self(3500);
    pub const ProximityProgrammablePrefragmented: Self = Self(3600);
    pub const ProximityInfrared: Self = Self(3700);
    pub const Command: Self = Self(4000);
    pub const CommandElectronicRemotelySet: Self = Self(4100);
    pub const Altitude: Self = Self(5000);
    pub const AltitudeRadioAltimeter: Self = Self(5100);
    pub const AltitudeAirBurst: Self = Self(5200);
    pub const Depth: Self = Self(6000);
    pub const Acoustic: Self = Self(7000);
    pub const Pressure: Self = Self(8000);
    pub const PressureDelay: Self = Self(8010);
    pub const Inert: Self = Self(8100);
    pub const Dummy: Self = Self(8110);
    pub const Practice: Self = Self(8120);
    pub const PlugRepresenting: Self = Self(8130);
    pub const Training: Self = Self(8150);
    pub const Pyrotechnic: Self = Self(9000);
    pub const PyrotechnicDelay: Self = Self(9010);
    pub const ElectroOptical: Self = Self(9100);
    pub const Electromechanical: Self = Self(9110);
    pub const ElectromechanicalNose: Self = Self(9120);
    pub const Strikerless: Self = Self(9200);
    pub const StrikerlessNoseImpact: Self = Self(9210);
    pub const StrikerlessCompressionIgnition: Self = Self(9220);
    pub const CompressionIgnition: Self = Self(9300);
    pub const CompressionIgnitionStrikerlessNoseImpact: Self = Self(9310);
    pub const Percussion: Self = Self(9400);
    pub const PercussionInstantaneous: Self = Self(9410);
    pub const Electronic: Self = Self(9500);
    pub const ElectronicInternallyMounted: Self = Self(9510);
    pub const ElectronicRangeSetting: Self = Self(9520);
    pub const ElectronicProgrammed: Self = Self(9530);
    pub const Mechanical: Self = Self(9600);
    pub const MechanicalNose: Self = Self(9610);
    pub const MechanicalTail: Self = Self(9620);

    pub fn description(self) -> &'static str {
        match self.0 {
            0 => "Other",
            10 => "Intelligent Influence",
            20 => "Sensor",
            30 => "Self-destruct",
            40 => "Ultra Quick",
            50 => "Body",
            60 => "Deep Intrusion",
            100 => "Multifunction",
            200 => "Point Detonation (PD)",
            300 => "Base Detonation (BD)",
            1000 => "Contact",
            1100 => "Contact, Instant (Impact)",
            1200 => "Contact, Delayed",
            1201 => "Contact, Delayed, 10 ms Delay",
            1202 => "Contact, Delayed, 20 ms Delay",
            1205 => "Contact, Delayed, 50 ms Delay",
            1206 => "Contact, Delayed, 60 ms Delay",
            1210 => "Contact, Delayed, 100 ms Delay",
            1212 => "Contact, Delayed, 125 ms Delay",
            1225 => "Contact, Delayed, 250 ms Delay",
            1250 => "Contact, Delayed, 5 ms Delay",
            1251 => "Contact, Delayed, 15 ms Delay",
            1252 => "Contact, Delayed, 25 ms Delay",
            1253 => "Contact, Delayed, 30 ms Delay",
            1254 => "Contact, Delayed, 35 ms Delay",
            1255 => "Contact, Delayed, 40 ms Delay",
            1256 => "Contact, Delayed, 45 ms Delay",
            1257 => "Contact, Delayed, 90 ms Delay",
            1258 => "Contact, Delayed, 120 ms Delay",
            1259 => "Contact, Delayed, 180 ms Delay",
            1260 => "Contact, Delayed, 240 ms Delay",
            1300 => "Contact, Electronic (Oblique Contact)",
            1400 => "Contact, Graze",
            1500 => "Contact, Crush",
            1600 => "Contact, Hydrostatic",
            1700 => "Contact, Mechanical",
            1800 => "Contact, Chemical",
            1900 => "Contact, Piezoelectric",
            1910 => "Contact, Point Initiating",
            1920 => "Contact, Point Initiating, Base Detonating",
            1930 => "Contact, Base Detonating",
            1940 => "Contact, Ballistic Cap and Base",
            1950 => "Contact, Base",
            1960 => "Contact, Nose",
            1970 => "Contact, Fitted in Standoff Probe",
            1980 => "Contact, Non-aligned",
            2000 => "Timed",
            2100 => "Timed, Programmable",
            2200 => "Timed, Burnout",
            2300 => "Timed, Pyrotechnic",
            2400 => "Timed, Electronic",
            2500 => "Timed, Base Delay",
            2600 => "Timed, Reinforced Nose Impact Delay",
            2700 => "Timed, Short Delay Impact",
            2701 => "Timed, Short Delay Impact, 10 ms Delay",
            2702 => "Timed, Short Delay Impact, 20 ms Delay",
            2705 => "Timed, Short Delay Impact, 50 ms Delay",
            2706 => "Timed, Short Delay Impact, 60 ms Delay",
            2710 => "Timed, Short Delay Impact, 100 ms Delay",
            2712 => "Timed, Short Delay Impact, 125 ms Delay",
            2725 => "Timed, Short Delay Impact, 250 ms Delay",
            2800 => "Timed, Nose Mounted Variable Delay",
            2900 => "Timed, Long Delay Side",
            2910 => "Timed, Selectable Delay",
            2920 => "Timed, Impact",
            2930 => "Timed, Sequence",
            3000 => "Proximity",
            3100 => "Proximity, Active Laser",
            3200 => "Proximity, Magnetic (Magpolarity)",
            3300 => "Proximity, Active Radar (Doppler Radar)",
            3400 => "Proximity, Radio Frequency (RF)",
            3500 => "Proximity, Programmable",
            3600 => "Proximity, Programmable, Prefragmented",
            3700 => "Proximity, Infrared",
            4000 => "Command",
            4100 => "Command, Electronic, Remotely Set",
            5000 => "Altitude",
            5100 => "Altitude, Radio Altimeter",
            5200 => "Altitude, Air Burst",
            6000 => "Depth",
            7000 => "Acoustic",
            8000 => "Pressure",
            8010 => "Pressure, Delay",
            8100 => "Inert",
            8110 => "Dummy",
            8120 => "Practice",
            8130 => "Plug Representing",
            8150 => "Training",
            9000 => "Pyrotechnic",
            9010 => "Pyrotechnic, Delay",
            9100 => "Electro-optical",
            9110 => "Electromechanical",
            9120 => "Electromechanical, Nose",
            9200 => "Strikerless",
            9210 => "Strikerless, Nose Impact",
            9220 => "Strikerless, Compression-Ignition",
            9300 => "Compression-Ignition",
            9310 => "Compression-Ignition, Strikerless, Nose Impact",
            9400 => "Percussion",
            9410 => "Percussion, Instantaneous",
            9500 => "Electronic",
            9510 => "Electronic, Internally Mounted",
            9520 => "Electronic, Range Setting",
            9530 => "Electronic, Programmed",
            9600 => "Mechanical",
            9610 => "Mechanical, Nose",
            9620 => "Mechanical, Tail",
            _ => "Unknown",
        }
    }
}

impl Marshal for FuseType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.0.to_be_bytes())
    }
}

impl Unmarshal for FuseType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 2];
        r.read_exact(&mut buf)?;
        Ok(Self(u16::from_be_bytes(buf)))
    }
}

impl PduSize for FuseType {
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
        let original = FuseType::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 2);
        let decoded = FuseType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_value_preserved() {
        let original = FuseType(9999);
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        let decoded = FuseType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
        assert_eq!(decoded.description(), "Unknown");
    }
}
