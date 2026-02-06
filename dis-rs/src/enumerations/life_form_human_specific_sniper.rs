use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Sniper [UID 481] (SISO-REF-010 uid 481)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificSniper {
    #[default]
    Other = 0,
    _58mmQbu88 = 1,
    _762mmC3 = 30,
    _762mmFrF2 = 31,
    _762mmAwmF = 32,
    _762mmG3Sg1 = 33,
    _762mmGalilSniper = 34,
    _762mmL96a1 = 35,
    _762mmM14Dmr = 36,
    _762mmM24SniperWeaponSystem = 37,
    _762mmM40a1A3 = 38,
    _762mmSteyrSsg69 = 39,
    _762mmSvd = 40,
    _762mmType79 = 41,
    _762mmSr25Mk11 = 42,
    _762mmAwSr98 = 43,
    _762mmBlaserR93 = 44,
    _762mmM2010EnhancedSniperRifle = 45,
    _762mmM110SemiAutomaticSniperSystem = 46,
    _762mmL129a1 = 47,
    _762mmSakoTrg22 = 48,
    _762mmColtCanadaC20Dmr = 49,
    _762mmBren2Pps = 50,
    _762mmZbroyarVpr308 = 51,
    _762mmZbroyarUar10 = 52,
    _762mmFort301 = 53,
    _762mmAwm300Winchester = 54,
    _762mmCz750 = 55,
    _762mmMk22Mod0Asr = 56,
    _762mmMk22Psr = 57,
    _762mmMk13Mod7 = 58,
    _77mmType99 = 100,
    _858mmBlaserR93Tactical2 = 105,
    _86mmSakoTrg42 = 106,
    _86mmAwsm338LapuaMagnum = 107,
    _9mmVssVintorez = 110,
    _95mm1036mmCheyTacM200 = 120,
    _127mmSteyrHs50 = 170,
    _127mmM82a1aSpecialApplicationsScopedRifle = 171,
    _127mmNsv = 172,
    _127mmOsv96 = 173,
    _127mmRangemaster50 = 174,
    _127mmV94 = 175,
    _127mmM107 = 176,
    _127mmZviFalconOp99 = 177,
    _127mmSnipexRhinoHunter = 178,
    _127mmSnipexAlligator = 179,
    _127mmDesertTechHti = 180,
    _127mmAw50 = 181,
    _145mmSnipexTRex = 190,
    _20mmDenelNtw20 = 200,
}

impl LifeFormHumanSpecificSniper {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::_58mmQbu88),
            30 => Some(Self::_762mmC3),
            31 => Some(Self::_762mmFrF2),
            32 => Some(Self::_762mmAwmF),
            33 => Some(Self::_762mmG3Sg1),
            34 => Some(Self::_762mmGalilSniper),
            35 => Some(Self::_762mmL96a1),
            36 => Some(Self::_762mmM14Dmr),
            37 => Some(Self::_762mmM24SniperWeaponSystem),
            38 => Some(Self::_762mmM40a1A3),
            39 => Some(Self::_762mmSteyrSsg69),
            40 => Some(Self::_762mmSvd),
            41 => Some(Self::_762mmType79),
            42 => Some(Self::_762mmSr25Mk11),
            43 => Some(Self::_762mmAwSr98),
            44 => Some(Self::_762mmBlaserR93),
            45 => Some(Self::_762mmM2010EnhancedSniperRifle),
            46 => Some(Self::_762mmM110SemiAutomaticSniperSystem),
            47 => Some(Self::_762mmL129a1),
            48 => Some(Self::_762mmSakoTrg22),
            49 => Some(Self::_762mmColtCanadaC20Dmr),
            50 => Some(Self::_762mmBren2Pps),
            51 => Some(Self::_762mmZbroyarVpr308),
            52 => Some(Self::_762mmZbroyarUar10),
            53 => Some(Self::_762mmFort301),
            54 => Some(Self::_762mmAwm300Winchester),
            55 => Some(Self::_762mmCz750),
            56 => Some(Self::_762mmMk22Mod0Asr),
            57 => Some(Self::_762mmMk22Psr),
            58 => Some(Self::_762mmMk13Mod7),
            100 => Some(Self::_77mmType99),
            105 => Some(Self::_858mmBlaserR93Tactical2),
            106 => Some(Self::_86mmSakoTrg42),
            107 => Some(Self::_86mmAwsm338LapuaMagnum),
            110 => Some(Self::_9mmVssVintorez),
            120 => Some(Self::_95mm1036mmCheyTacM200),
            170 => Some(Self::_127mmSteyrHs50),
            171 => Some(Self::_127mmM82a1aSpecialApplicationsScopedRifle),
            172 => Some(Self::_127mmNsv),
            173 => Some(Self::_127mmOsv96),
            174 => Some(Self::_127mmRangemaster50),
            175 => Some(Self::_127mmV94),
            176 => Some(Self::_127mmM107),
            177 => Some(Self::_127mmZviFalconOp99),
            178 => Some(Self::_127mmSnipexRhinoHunter),
            179 => Some(Self::_127mmSnipexAlligator),
            180 => Some(Self::_127mmDesertTechHti),
            181 => Some(Self::_127mmAw50),
            190 => Some(Self::_145mmSnipexTRex),
            200 => Some(Self::_20mmDenelNtw20),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::_58mmQbu88 => "5.8mm QBU-88 (Type 88)",
            Self::_762mmC3 => "7.62mm C3",
            Self::_762mmFrF2 => "7.62mm FR F2",
            Self::_762mmAwmF => "7.62mm AWM-F (G22)",
            Self::_762mmG3Sg1 => "7.62mm G3 SG/1",
            Self::_762mmGalilSniper => "7.62mm Galil Sniper",
            Self::_762mmL96a1 => "7.62mm L96A1",
            Self::_762mmM14Dmr => "7.62mm M14 DMR",
            Self::_762mmM24SniperWeaponSystem => "7.62mm M24 Sniper Weapon System (SWS)",
            Self::_762mmM40a1A3 => "7.62mm M40A1/A3",
            Self::_762mmSteyrSsg69 => "7.62mm Steyr SSG 69",
            Self::_762mmSvd => "7.62mm SVD (Dragunov)",
            Self::_762mmType79 => "7.62mm TYPE 79",
            Self::_762mmSr25Mk11 => "7.62mm SR-25 MK11",
            Self::_762mmAwSr98 => "7.62mm AW SR-98",
            Self::_762mmBlaserR93 => "7.62mm Blaser R93",
            Self::_762mmM2010EnhancedSniperRifle => "7.62mm M2010 Enhanced Sniper Rifle (ESR)",
            Self::_762mmM110SemiAutomaticSniperSystem => "7.62mm M110 Semi-Automatic Sniper System (SASS)",
            Self::_762mmL129a1 => "7.62mm L129A1",
            Self::_762mmSakoTrg22 => "7.62mm Sako TRG-22",
            Self::_762mmColtCanadaC20Dmr => "7.62mm Colt Canada C20 DMR",
            Self::_762mmBren2Pps => "7.62mm BREN 2 PPS",
            Self::_762mmZbroyarVpr308 => "7.62mm Zbroyar VPR-308 (Sniper version of Z-008)",
            Self::_762mmZbroyarUar10 => "7.62mm Zbroyar UAR-10",
            Self::_762mmFort301 => "7.62mm Fort-301",
            Self::_762mmAwm300Winchester => "7.62mm AWM .300 Winchester",
            Self::_762mmCz750 => "7.62mm CZ 750",
            Self::_762mmMk22Mod0Asr => "7.62mm MK22 Mod 0 ASR (.300 cal/.338 cal)",
            Self::_762mmMk22Psr => "7.62mm MK22 PSR (.300 cal/.338 cal)",
            Self::_762mmMk13Mod7 => "7.62mm MK13 Mod 7 (.300 Winchester)",
            Self::_77mmType99 => "7.7mm TYPE 99",
            Self::_858mmBlaserR93Tactical2 => "8.58mm Blaser R93 Tactical 2",
            Self::_86mmSakoTrg42 => "8.6mm Sako TRG-42",
            Self::_86mmAwsm338LapuaMagnum => "8.6mm AWSM .338 Lapua Magnum",
            Self::_9mmVssVintorez => "9mm VSS Vintorez",
            Self::_95mm1036mmCheyTacM200 => "9.5mm/10.36mm CheyTac M200 (.375 cal/.408 cal)",
            Self::_127mmSteyrHs50 => "12.7mm Steyr HS .50",
            Self::_127mmM82a1aSpecialApplicationsScopedRifle => "12.7mm M82A1A Special Applications Scoped Rifle (SASR)",
            Self::_127mmNsv => "12.7mm NSV",
            Self::_127mmOsv96 => "12.7mm OSV-96",
            Self::_127mmRangemaster50 => "12.7mm Rangemaster 50",
            Self::_127mmV94 => "12.7mm V94",
            Self::_127mmM107 => "12.7mm M107",
            Self::_127mmZviFalconOp99 => "12.7mm ZVI Falcon OP99",
            Self::_127mmSnipexRhinoHunter => "12.7mm Snipex Rhino Hunter",
            Self::_127mmSnipexAlligator => "12.7mm Snipex Alligator",
            Self::_127mmDesertTechHti => "12.7mm Desert Tech HTI (.375 cal/.408 cal/.416 cal/.50 cal)",
            Self::_127mmAw50 => "12.7mm AW50 (.50 cal BMG)",
            Self::_145mmSnipexTRex => "14.5mm Snipex T-Rex",
            Self::_20mmDenelNtw20 => "20mm Denel NTW-20",
        }
    }
}


impl Marshal for LifeFormHumanSpecificSniper {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificSniper {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificSniper {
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
        let original = LifeFormHumanSpecificSniper::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificSniper::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificSniper::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificSniper::Other);
    }
}
