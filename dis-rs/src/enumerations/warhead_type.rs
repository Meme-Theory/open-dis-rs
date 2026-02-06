use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Munition Descriptor-Warhead [UID 60] (SISO-REF-010 uid 60)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WarheadType(pub u16);

#[allow(non_upper_case_globals)]
impl WarheadType {
    pub const Other: Self = Self(0);
    pub const Cargo: Self = Self(10);
    pub const FuelAirExplosive: Self = Self(20);
    pub const GlassBeads: Self = Self(30);
    pub const _1Um: Self = Self(31);
    pub const _5Um: Self = Self(32);
    pub const _10Um: Self = Self(33);
    pub const HighExplosive: Self = Self(1000);
    pub const HePlastic: Self = Self(1100);
    pub const HeIncendiary: Self = Self(1200);
    pub const HeFragmentation: Self = Self(1300);
    pub const HeAntiTank: Self = Self(1400);
    pub const HeBomblets: Self = Self(1500);
    pub const HeShapedCharge: Self = Self(1600);
    pub const HeContinuousRod: Self = Self(1610);
    pub const HeTungstenBall: Self = Self(1615);
    pub const HeBlastFragmentation: Self = Self(1620);
    pub const HeSteerableDartsWithHe: Self = Self(1625);
    pub const HeDarts: Self = Self(1630);
    pub const HeFlechettes: Self = Self(1635);
    pub const HeDirectedFragmentation: Self = Self(1640);
    pub const HeSemiArmorPiercing: Self = Self(1645);
    pub const HeShapedChargeFragmentation: Self = Self(1650);
    pub const HeSemiArmorPiercingFragmentation: Self = Self(1655);
    pub const HeHollowCharge: Self = Self(1660);
    pub const HeDoubleHollowCharge: Self = Self(1665);
    pub const HeGeneralPurpose: Self = Self(1670);
    pub const HeBlastPenetrator: Self = Self(1675);
    pub const HeRodPenetrator: Self = Self(1680);
    pub const HeAntiPersonnel: Self = Self(1685);
    pub const HeShapedChargeFragmentationIncendiary: Self = Self(1690);
    pub const HePenetratorBlastFragmentation: Self = Self(1695);
    pub const Smoke: Self = Self(2000);
    pub const Wp: Self = Self(2005);
    pub const Fogo: Self = Self(2010);
    pub const Hc: Self = Self(2015);
    pub const Illumination: Self = Self(3000);
    pub const Practice: Self = Self(4000);
    pub const Blank: Self = Self(4001);
    pub const Dummy: Self = Self(4002);
    pub const Kinetic: Self = Self(5000);
    pub const Mines: Self = Self(6000);
    pub const Nuclear: Self = Self(7000);
    pub const NuclearImt: Self = Self(7010);
    pub const ChemicalGeneral: Self = Self(8000);
    pub const ChemicalBlisterAgent: Self = Self(8100);
    pub const Hd: Self = Self(8110);
    pub const ThickenedHd: Self = Self(8115);
    pub const DustyHd: Self = Self(8120);
    pub const L: Self = Self(8125);
    pub const Hn3: Self = Self(8130);
    pub const Hl: Self = Self(8135);
    pub const Cx: Self = Self(8140);
    pub const Dmmp: Self = Self(8145);
    pub const Dmhp: Self = Self(8150);
    pub const Dma: Self = Self(8155);
    pub const Dem: Self = Self(8160);
    pub const Px: Self = Self(8165);
    pub const ChemicalBloodAgent: Self = Self(8200);
    pub const Ac: Self = Self(8210);
    pub const Ck: Self = Self(8215);
    pub const Cg: Self = Self(8220);
    pub const ChemicalNerveAgent: Self = Self(8300);
    pub const Vx: Self = Self(8310);
    pub const ThickenedVx: Self = Self(8315);
    pub const DustyVx: Self = Self(8320);
    pub const Ga: Self = Self(8325);
    pub const ThickenedGa: Self = Self(8330);
    pub const DustyGa: Self = Self(8335);
    pub const Gb: Self = Self(8340);
    pub const ThickenedGb: Self = Self(8345);
    pub const DustyGb: Self = Self(8350);
    pub const Gd: Self = Self(8355);
    pub const ThickenedGd: Self = Self(8360);
    pub const DustyGd: Self = Self(8365);
    pub const Gf: Self = Self(8370);
    pub const ThickenedGf: Self = Self(8375);
    pub const DustyGf: Self = Self(8380);
    pub const Svx: Self = Self(8385);
    pub const Bis: Self = Self(8410);
    pub const Tcp: Self = Self(8415);
    pub const Ms: Self = Self(8425);
    pub const Tep: Self = Self(8430);
    pub const H2o: Self = Self(8445);
    pub const To1: Self = Self(8450);
    pub const To2: Self = Self(8455);
    pub const To3: Self = Self(8460);
    pub const SulfurHexafluoride: Self = Self(8465);
    pub const Aa: Self = Self(8470);
    pub const Hf: Self = Self(8475);
    pub const Biological: Self = Self(9000);
    pub const BiologicalVirus: Self = Self(9100);
    pub const BiologicalBacteria: Self = Self(9200);
    pub const BiologicalRickettsia: Self = Self(9300);
    pub const BiologicalGeneticallyModifiedMicroOrganisms: Self = Self(9400);
    pub const BiologicalToxin: Self = Self(9500);

    pub fn description(self) -> &'static str {
        match self.0 {
            0 => "Other",
            10 => "Cargo (Variable Submunitions)",
            20 => "Fuel/Air Explosive",
            30 => "Glass Beads",
            31 => "1 um",
            32 => "5 um",
            33 => "10 um",
            1000 => "High Explosive (HE)",
            1100 => "HE, Plastic",
            1200 => "HE, Incendiary",
            1300 => "HE, Fragmentation",
            1400 => "HE, Anti-Tank",
            1500 => "HE, Bomblets",
            1600 => "HE, Shaped Charge",
            1610 => "HE, Continuous Rod",
            1615 => "HE, Tungsten Ball",
            1620 => "HE, Blast Fragmentation",
            1625 => "HE, Steerable Darts with HE",
            1630 => "HE, Darts",
            1635 => "HE, Flechettes",
            1640 => "HE, Directed Fragmentation",
            1645 => "HE, Semi-Armor Piercing (SAP)",
            1650 => "HE, Shaped Charge Fragmentation",
            1655 => "HE, Semi-Armor Piercing, Fragmentation",
            1660 => "HE, Hollow Charge",
            1665 => "HE, Double Hollow Charge",
            1670 => "HE, General Purpose",
            1675 => "HE, Blast Penetrator",
            1680 => "HE, Rod Penetrator",
            1685 => "HE, Anti-Personnel",
            1690 => "HE, Shaped Charge, Fragmentation, Incendiary",
            1695 => "HE, Penetrator, Blast, Fragmentation",
            2000 => "Smoke",
            2005 => "WP (White Phosphorus)",
            2010 => "FOGO (Fog Oil)",
            2015 => "HC (HexaChloroEthane)",
            3000 => "Illumination",
            4000 => "Practice",
            4001 => "Blank",
            4002 => "Dummy",
            5000 => "Kinetic",
            6000 => "Mines",
            7000 => "Nuclear",
            7010 => "Nuclear, IMT",
            8000 => "Chemical, General",
            8100 => "Chemical, Blister Agent",
            8110 => "HD (Mustard)",
            8115 => "Thickened HD (Mustard)",
            8120 => "Dusty HD (Mustard)",
            8125 => "L (Lewisite)",
            8130 => "HN3 (Nitrogen Mustard)",
            8135 => "HL (Mustard/Lewisite)",
            8140 => "CX (Phosgene Oxime)",
            8145 => "DMMP (Phosphate Dimethyl Hydrogen)",
            8150 => "DMHP (Phosphite)",
            8155 => "DMA (Dimethyl Acrylate)",
            8160 => "DEM",
            8165 => "PX (P-xlene)",
            8200 => "Chemical, Blood Agent",
            8210 => "AC (HCN)",
            8215 => "CK (CNCI)",
            8220 => "CG (Phosgene)",
            8300 => "Chemical, Nerve Agent",
            8310 => "VX",
            8315 => "Thickened VX",
            8320 => "Dusty VX",
            8325 => "GA (Tabun)",
            8330 => "Thickened GA (Tabun)",
            8335 => "Dusty GA (Tabun)",
            8340 => "GB (Sarin)",
            8345 => "Thickened GB (Sarin)",
            8350 => "Dusty GB (Sarin)",
            8355 => "GD (Soman)",
            8360 => "Thickened GD (Soman)",
            8365 => "Dusty GD (Soman)",
            8370 => "GF",
            8375 => "Thickened GF",
            8380 => "Dusty GF",
            8385 => "SVX (Soviet VX)",
            8410 => "BIS",
            8415 => "TCP",
            8425 => "MS (Methyl Salicylate)",
            8430 => "TEP",
            8445 => "H2O (Water)",
            8450 => "TO1 (Toxic Organic 1)",
            8455 => "TO2 (Toxic Organic 2)",
            8460 => "TO3 (Toxic Organic 3)",
            8465 => "Sulfur Hexafluoride",
            8470 => "AA (Acetic Acid)",
            8475 => "HF (Hydrofluoric Acid)",
            9000 => "Biological",
            9100 => "Biological, Virus",
            9200 => "Biological, Bacteria",
            9300 => "Biological, Rickettsia",
            9400 => "Biological, Genetically Modified Micro-organisms",
            9500 => "Biological, Toxin",
            _ => "Unknown",
        }
    }
}

impl Marshal for WarheadType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.0.to_be_bytes())
    }
}

impl Unmarshal for WarheadType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 2];
        r.read_exact(&mut buf)?;
        Ok(Self(u16::from_be_bytes(buf)))
    }
}

impl PduSize for WarheadType {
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
        let original = WarheadType::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 2);
        let decoded = WarheadType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_value_preserved() {
        let original = WarheadType(9999);
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        let decoded = WarheadType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
        assert_eq!(decoded.description(), "Unknown");
    }
}
