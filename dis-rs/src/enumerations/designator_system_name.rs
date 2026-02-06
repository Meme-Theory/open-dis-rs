use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Designator System Name [UID 80] (SISO-REF-010 uid 80)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DesignatorSystemName(pub u16);

#[allow(non_upper_case_globals)]
impl DesignatorSystemName {
    pub const NotSpecified: Self = Self(0);
    pub const AnAaq4: Self = Self(1000);
    pub const AnAaq7: Self = Self(1100);
    pub const AnAaq8: Self = Self(1200);
    pub const AnAaq14Lantirn: Self = Self(1300);
    pub const AnAaq19: Self = Self(1400);
    pub const AnAaq22aSafire: Self = Self(1500);
    pub const AnAaq22bSafireLp: Self = Self(1600);
    pub const AnAaq22cStarSafireI: Self = Self(1700);
    pub const AnAaq22dBriteStar: Self = Self(1800);
    pub const AnAaq24: Self = Self(1900);
    pub const AnAaq25Lts: Self = Self(2000);
    pub const AnAaq28: Self = Self(2100);
    pub const AnAaq30: Self = Self(2200);
    pub const AnAaq32: Self = Self(2300);
    pub const AnAaq33Sniper: Self = Self(2400);
    pub const AnAaq37: Self = Self(2500);
    pub const AnAaq38: Self = Self(2600);
    pub const AnAaq40: Self = Self(2650);
    pub const AnAas32: Self = Self(2700);
    pub const AnAas35v: Self = Self(2800);
    pub const AnAas37: Self = Self(2900);
    pub const AnAas38: Self = Self(3000);
    pub const AnAas44: Self = Self(3100);
    pub const AnAas46: Self = Self(3200);
    pub const AnAas49: Self = Self(3300);
    pub const AnAas51: Self = Self(3400);
    pub const AnAas52MtsA: Self = Self(3500);
    pub const AnAlq10: Self = Self(3600);
    pub const AnAsq228: Self = Self(3700);
    pub const AnAvq25: Self = Self(4400);
    pub const AnAvq26: Self = Self(4500);
    pub const AnGvs5: Self = Self(4600);
    pub const AnPed1Lldr: Self = Self(4700);
    pub const TadsLrfD: Self = Self(4800);
    pub const MmsLrfD: Self = Self(4900);
    pub const Ah1CNite: Self = Self(5000);
    pub const Mates: Self = Self(5100);
    pub const Tcv115: Self = Self(5200);
    pub const Tim: Self = Self(5300);
    pub const Tms303: Self = Self(5400);
    pub const Tmy303: Self = Self(5500);
    pub const Alrad: Self = Self(5600);
    pub const Rftdl: Self = Self(5700);
    pub const Vvlr: Self = Self(5800);
    pub const P0705Hell: Self = Self(6000);
    pub const P0708Pulse: Self = Self(6100);
    pub const Held: Self = Self(6200);
    pub const Type105: Self = Self(6300);
    pub const Type118: Self = Self(6400);
    pub const Type121: Self = Self(6500);
    pub const Type126: Self = Self(6600);
    pub const Type629: Self = Self(6700);
    pub const Clds: Self = Self(6800);
    pub const Tav38: Self = Self(6900);
    pub const Tmv630: Self = Self(7000);
    pub const Altm1020: Self = Self(7100);
    pub const Alats: Self = Self(7200);
    pub const DarkStarLamps: Self = Self(7300);
    pub const GltdIi: Self = Self(7400);
    pub const MbtElrf: Self = Self(7500);
    pub const MarkVii: Self = Self(7600);
    pub const SireV: Self = Self(7700);
    pub const AnAaq16b: Self = Self(7800);
    pub const AnAaq16dAesop: Self = Self(7900);
    pub const AnAaq21StarSafireIii: Self = Self(8000);
    pub const AnAaq22eBriteStar: Self = Self(8100);
    pub const AnAaq36StarSafireIi: Self = Self(8200);
    pub const AnAas38aNiteHawk: Self = Self(8300);
    pub const AnAas38bNiteHawk: Self = Self(8400);
    pub const AnAas44c: Self = Self(8500);
    pub const AnAas53Csp: Self = Self(8600);
    pub const AnAsq28Atflir: Self = Self(8700);
    pub const AnDas1MtsB: Self = Self(8800);
    pub const AnPaq1Ltd: Self = Self(8900);
    pub const AnPaq3Mule: Self = Self(9000);
    pub const AnPeq1Soflam: Self = Self(9090);
    pub const AnPeq3: Self = Self(9100);
    pub const AnPeq15Atpial: Self = Self(9140);
    pub const AnPeq18Izlid1000p: Self = Self(9150);
    pub const AnTvq2GVlld: Self = Self(9200);
    pub const AnZsq2: Self = Self(9300);
    pub const AnZsq22: Self = Self(9400);
    pub const Circm: Self = Self(9500);
    pub const Guardian: Self = Self(9600);
    pub const Izlid200p: Self = Self(9700);
    pub const Izlid1000pW: Self = Self(9800);
    pub const Mms: Self = Self(9900);
    pub const MTadsPnvsArrowhead: Self = Self(10000);
    pub const Rbs70: Self = Self(10100);
    pub const Rbs90: Self = Self(10200);
    pub const TadsPnvs: Self = Self(10300);
    pub const Colibri: Self = Self(10400);
    pub const Damocles: Self = Self(10500);
    pub const I251Shkval: Self = Self(10600);
    pub const Kps53avEots: Self = Self(10700);
    pub const StarSafire380: Self = Self(10800);
    pub const JanusTEos: Self = Self(10900);
    pub const LotharEos: Self = Self(11000);
    pub const Mk46Mod1Eos: Self = Self(11100);
    pub const Mtk201meEos: Self = Self(11200);
    pub const ThalesMiradorMk2Eos: Self = Self(11300);
    pub const Tpn1m4923Eos: Self = Self(11400);
    pub const Mx10: Self = Self(11500);
    pub const Mx15: Self = Self(11600);
    pub const Mx20: Self = Self(11700);
    pub const AnDas4MtsB: Self = Self(11800);
    pub const AnAas53CsPv3Tla: Self = Self(11900);

    pub fn description(self) -> &'static str {
        match self.0 {
            0 => "Not Specified",
            1000 => "AN/AAQ-4",
            1100 => "AN/AAQ-7",
            1200 => "AN/AAQ-8",
            1300 => "AN/AAQ-14 LANTIRN",
            1400 => "AN/AAQ-19",
            1500 => "AN/AAQ-22A; SAFIRE",
            1600 => "AN/AAQ-22B; SAFIRE LP",
            1700 => "AN/AAQ-22C; Star SAFIRE I",
            1800 => "AN/AAQ-22D; BRITE Star",
            1900 => "AN/AAQ-24(V) DIRCM; Nemesis",
            2000 => "AN/AAQ-25 LTS",
            2100 => "AN/AAQ-28(V) LITENING II",
            2200 => "AN/AAQ-30",
            2300 => "AN/AAQ-32",
            2400 => "AN/AAQ-33; Sniper",
            2500 => "AN/AAQ-37",
            2600 => "AN/AAQ-38",
            2650 => "AN/AAQ-40",
            2700 => "AN/AAS-32",
            2800 => "AN/AAS-35V",
            2900 => "AN/AAS-37",
            3000 => "AN/AAS-38",
            3100 => "AN/AAS-44(V)",
            3200 => "AN/AAS-46",
            3300 => "AN/AAS-49",
            3400 => "AN/AAS-51",
            3500 => "AN/AAS-52; MTS-A",
            3600 => "AN/ALQ-10",
            3700 => "AN/ASQ-228",
            4400 => "AN/AVQ-25",
            4500 => "AN/AVQ-26",
            4600 => "AN/GVS-5",
            4700 => "AN/PED-1 LLDR",
            4800 => "TADS LRF/D",
            4900 => "MMS LRF/D",
            5000 => "AH-1 C-NITE",
            5100 => "MATES",
            5200 => "TCV 115",
            5300 => "TIM",
            5400 => "TMS 303",
            5500 => "TMY 303",
            5600 => "ALRAD",
            5700 => "RFTDL",
            5800 => "VVLR",
            6000 => "P0705 HELL",
            6100 => "P0708 PULSE",
            6200 => "HELD",
            6300 => "TYPE 105",
            6400 => "TYPE 118",
            6500 => "TYPE 121",
            6600 => "TYPE 126",
            6700 => "TYPE 629",
            6800 => "CLDS",
            6900 => "TAV-38",
            7000 => "TMV 630",
            7100 => "ALTM 1020",
            7200 => "ALATS",
            7300 => "Dark Star/LAMPS",
            7400 => "GLTD II",
            7500 => "MBT-ELRF",
            7600 => "Mark VII",
            7700 => "SIRE V",
            7800 => "AN/AAQ-16B",
            7900 => "AN/AAQ-16D; AESOP",
            8000 => "AN/AAQ-21; Star SAFIRE III",
            8100 => "AN/AAQ-22E; BRITE Star",
            8200 => "AN/AAQ-36; Star SAFIRE II",
            8300 => "AN/AAS-38A; Nite Hawk",
            8400 => "AN/AAS-38B; Nite Hawk",
            8500 => "AN/AAS-44C(V)",
            8600 => "AN/AAS-53; CSP",
            8700 => "AN/ASQ-28 ATFLIR",
            8800 => "AN/DAS-1; MTS-B",
            8900 => "AN/PAQ-1 LTD",
            9000 => "AN/PAQ-3 MULE",
            9090 => "AN/PEQ-1; SOFLAM",
            9100 => "AN/PEQ-3",
            9140 => "AN/PEQ-15; ATPIAL",
            9150 => "AN/PEQ-18; IZLID 1000P",
            9200 => "AN/TVQ-2 G/VLLD",
            9300 => "AN/ZSQ-2(V)1 EOS",
            9400 => "AN/ZSQ-2(V)2 EOS",
            9500 => "CIRCM",
            9600 => "Guardian",
            9700 => "IZLID 200P",
            9800 => "IZLID 1000P-W",
            9900 => "MMS",
            10000 => "M-TADS/PNVS; Arrowhead",
            10100 => "RBS-70",
            10200 => "RBS-90",
            10300 => "TADS/PNVS",
            10400 => "COLIBRI",
            10500 => "Damocles",
            10600 => "I-251 Shkval",
            10700 => "KPS-53AV EOTS",
            10800 => "Star SAFIRE 380",
            10900 => "JANUS-T EOS",
            11000 => "LOTHAR EOS",
            11100 => "MK46 MOD 1 EOS",
            11200 => "MTK-201ME EOS",
            11300 => "Thales Mirador Mk2 EOS",
            11400 => "TPN-1M-49-23 EOS",
            11500 => "MX-10",
            11600 => "MX-15",
            11700 => "MX-20",
            11800 => "AN/DAS-4; MTS-B",
            11900 => "AN/AAS-53; CSPv3 TLA",
            _ => "Unknown",
        }
    }
}

impl Marshal for DesignatorSystemName {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.0.to_be_bytes())
    }
}

impl Unmarshal for DesignatorSystemName {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 2];
        r.read_exact(&mut buf)?;
        Ok(Self(u16::from_be_bytes(buf)))
    }
}

impl PduSize for DesignatorSystemName {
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
        let original = DesignatorSystemName::NotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 2);
        let decoded = DesignatorSystemName::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_value_preserved() {
        let original = DesignatorSystemName(9999);
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        let decoded = DesignatorSystemName::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
        assert_eq!(decoded.description(), "Unknown");
    }
}
