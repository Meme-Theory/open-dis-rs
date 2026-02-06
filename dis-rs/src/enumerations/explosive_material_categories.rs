use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Explosive Material Categories [UID 310] (SISO-REF-010 uid 310)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExplosiveMaterialCategories(pub u16);

#[allow(non_upper_case_globals)]
impl ExplosiveMaterialCategories {
    pub const NoStatement: Self = Self(0);
    pub const Avgas: Self = Self(10);
    pub const JetFuel: Self = Self(11);
    pub const Jp4: Self = Self(12);
    pub const Jp5: Self = Self(13);
    pub const Jp7: Self = Self(14);
    pub const Jp8: Self = Self(15);
    pub const Jp10MissileFuel: Self = Self(16);
    pub const Jpts: Self = Self(17);
    pub const JetA: Self = Self(18);
    pub const JetA1: Self = Self(19);
    pub const JetB: Self = Self(20);
    pub const JetBiofuel: Self = Self(21);
    pub const GasolinePetrol: Self = Self(151);
    pub const DieselFuel: Self = Self(152);
    pub const Ethanol: Self = Self(153);
    pub const E85Ethanol: Self = Self(154);
    pub const FuelOil: Self = Self(155);
    pub const Kerosene: Self = Self(156);
    pub const CrudeOil: Self = Self(157);
    pub const LightCrudeOil: Self = Self(158);
    pub const LiquidPetroleumGas: Self = Self(159);
    pub const Rp1RocketFuel: Self = Self(160);
    pub const Lh2RocketFuel: Self = Self(161);
    pub const LoxRocketFuel: Self = Self(162);
    pub const Alcohol: Self = Self(164);
    pub const Hydrogen: Self = Self(166);
    pub const Nitroglycerin: Self = Self(301);
    pub const Anfo: Self = Self(302);
    pub const Dynamite: Self = Self(451);
    pub const Tnt: Self = Self(452);
    pub const Rdx: Self = Self(453);
    pub const Petn: Self = Self(454);
    pub const Hmx: Self = Self(455);
    pub const C4: Self = Self(456);
    pub const CompositionC4: Self = Self(457);
    pub const NaturalGas: Self = Self(601);
    pub const Butane: Self = Self(602);
    pub const Propane: Self = Self(603);
    pub const Helium: Self = Self(604);
    pub const Hydrogen2: Self = Self(605);
    pub const Dust: Self = Self(801);
    pub const GrainDust: Self = Self(802);
    pub const FlourDust: Self = Self(803);
    pub const SugarDust: Self = Self(804);

    pub fn description(self) -> &'static str {
        match self.0 {
            0 => "No Statement",
            10 => "AVGAS (Aviation Gas)",
            11 => "Jet Fuel (Unspecified)",
            12 => "JP-4 (F-40/JET B)",
            13 => "JP-5 (F-44/JET A)",
            14 => "JP-7",
            15 => "JP-8 (F-34/JET A-1)",
            16 => "JP-10 Missile Fuel",
            17 => "JPTS",
            18 => "Jet A",
            19 => "Jet A-1",
            20 => "Jet B",
            21 => "Jet Biofuel",
            151 => "Gasoline/Petrol (Unspecified Octane)",
            152 => "Diesel Fuel (Unspecified Grade)",
            153 => "Ethanol",
            154 => "E85 Ethanol",
            155 => "Fuel Oil",
            156 => "Kerosene",
            157 => "Crude Oil (Unspecified)",
            158 => "Light Crude Oil",
            159 => "Liquid Petroleum Gas (LPG)",
            160 => "RP-1 Rocket Fuel",
            161 => "LH-2 Rocket Fuel",
            162 => "LOX Rocket Fuel",
            164 => "Alcohol",
            166 => "Hydrogen (Liquid)",
            301 => "Nitroglycerin (NG)",
            302 => "ANFO",
            451 => "Dynamite",
            452 => "TNT",
            453 => "RDX",
            454 => "PETN",
            455 => "HMX",
            456 => "C-4",
            457 => "Composition C-4",
            601 => "Natural Gas (NG)",
            602 => "Butane",
            603 => "Propane",
            604 => "Helium",
            605 => "Hydrogen (Gaseous)",
            801 => "Dust (Unspecified Type)",
            802 => "Grain Dust",
            803 => "Flour Dust",
            804 => "Sugar Dust",
            _ => "Unknown",
        }
    }
}

impl Marshal for ExplosiveMaterialCategories {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.0.to_be_bytes())
    }
}

impl Unmarshal for ExplosiveMaterialCategories {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 2];
        r.read_exact(&mut buf)?;
        Ok(Self(u16::from_be_bytes(buf)))
    }
}

impl PduSize for ExplosiveMaterialCategories {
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
        let original = ExplosiveMaterialCategories::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 2);
        let decoded = ExplosiveMaterialCategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_value_preserved() {
        let original = ExplosiveMaterialCategories(9999);
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        let decoded = ExplosiveMaterialCategories::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
        assert_eq!(decoded.description(), "Unknown");
    }
}
