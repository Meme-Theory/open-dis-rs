use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Machine Guns [UID 516] (SISO-REF-010 uid 516)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificMachineGuns {
    #[default]
    Other = 0,
    _556x45mmXm214MicrogunSixPak = 10,
    _762x51mmM134Xm196Minigun = 11,
    _556x45mmM249FnMinimiSawLmg = 20,
    _556x45mmFnMinimiMk3Lmg = 21,
    _762x51mmFnMinimi762Mk3Gpmg = 22,
    _762x63mmM1941Johnson = 25,
    _762x63mmM1918Bar = 26,
    _762x51mmM1919a4Mk21Mod0BrowningMmg = 27,
    _762x63mmM1919a6BrowningMmg = 28,
    _762x51mmM37BrowningMmg = 29,
    _556x45mmAresShrike556Lmg = 30,
    _556x45mmLsatLmg = 31,
    _556x45mmCmg1Lmg = 32,
    _556x45mmCmg2Lmg = 33,
    _556x45mmStoner63aLmg = 34,
    _556x45mmUltimax100Lmg = 35,
    _556x54mmBerettaAs7090Lmg = 36,
    _556x45mmCetmeAmeliLmg = 37,
    _556x45mmImiNegevLmg = 38,
    _556x45mmInsasLmg = 39,
    _556x45mmAugLmg = 40,
    _556x45mmAugHbarLmg = 41,
    _556x45mmHkMg4Lmg = 43,
    _556x45mmHk23Gr9Lmg = 44,
    _556x45mmM27IarSaw = 46,
    _556x45mmL86Lsw = 47,
    _556x45mmDaewooK3Lmg = 48,
    _556x45mmVectorMiniSsGpmg = 49,
    _762x51mmM60Gpmg = 50,
    _762x51mmM60e3Gpmg = 51,
    _762x51mmM60e4Gpmg = 52,
    _762x51mmM60e6Gpmg = 53,
    _762x51mmMark48Gmpg = 55,
    _762x51mmM240FnMag58Gpmg = 58,
    _762x51mmM240e4M240bGpmg = 59,
    _762x51mmM240e1M240dGpmg = 60,
    _762x51mmM240gGpmg = 61,
    _762x51mmM240e5M240hGpmg = 62,
    _762x51mmM240lGpmg = 63,
    _762x39mmKk62Lmg = 65,
    _762x51mmVectorSs77Gpmg = 70,
    _762x51mmSigMg7103Gpmg = 71,
    _762x51mmSterling762Gmpg = 72,
    _762x51mmSumitomoType62Gpmg = 73,
    _762x51mmDaewooK12Gpmg = 74,
    _762x51mmMg51Gpmg = 75,
    _762x51mmRheinmetallMg3 = 76,
    _762x51mmRheinmetallMg3kws = 77,
    _762x51mmMg5Hk121Gpmg = 80,
    _762x51mmHk21Gpmg = 81,
    _762x51mmAa52Gpmp = 85,
    _762x51mmUkm2000Gpmg = 86,
    _762x54mmUkVz59Gpmg = 88,
    _792x57mmMg42Gpmg = 89,
    _127x99mmM2a1BrowningHmg = 100,
    _127x99mmM2hbBrowningHmg = 101,
    _127x99mmM2hbQcbBrowningHmg = 102,
    _127x99mmM85cHmg = 105,
    _127x99mmRheinmetallRmg50Hmg = 108,
    _127x99mmHk25Hmg = 110,
    _127x99mmCis50mg = 112,
    _545x39mmIp2Lmg = 120,
    _545x39mmNikonovLmg = 121,
    _545x39mmM74Rpk = 122,
    _762x39mmM43Rpk = 125,
    _762x39mmRpdSaw = 126,
    _762x39mmZastavaM72 = 127,
    _762x39mmType81Lmg = 128,
    _762x51mmZastavaM77 = 135,
    _762x54mmPkGpmg = 140,
    _762x54mmAek999Gpmp = 141,
    _762x54mmPechenegGpmg = 142,
    _762x54mmZastavaM84 = 143,
    _762x54mmType67Gpmg = 144,
    _762x54mmType80Gpmg = 145,
    _762x54mmPkpGpmg = 146,
    _127x108mmNsvHmg = 150,
    _127x108mmKordHmg = 151,
    _127x108mmKpd127Hmg = 152,
    _127x108mmZastavaM02CoyotoeHmg = 153,
    _127x108mmZastavaM87 = 154,
    _127x108mmType77Hmg = 155,
    _127x108mmW85Hmg = 156,
    _127x108mmType90Hmg = 157,
    _58x42mmQjy88Lmg = 164,
    _58x42mmQbb95Dbp87Lmg = 165,
    _556x45mmQbb951Lmg = 166,
    _68mmM250NextGenerationSquadWeapon = 170,
}

impl LifeFormHumanSpecificMachineGuns {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            10 => Some(Self::_556x45mmXm214MicrogunSixPak),
            11 => Some(Self::_762x51mmM134Xm196Minigun),
            20 => Some(Self::_556x45mmM249FnMinimiSawLmg),
            21 => Some(Self::_556x45mmFnMinimiMk3Lmg),
            22 => Some(Self::_762x51mmFnMinimi762Mk3Gpmg),
            25 => Some(Self::_762x63mmM1941Johnson),
            26 => Some(Self::_762x63mmM1918Bar),
            27 => Some(Self::_762x51mmM1919a4Mk21Mod0BrowningMmg),
            28 => Some(Self::_762x63mmM1919a6BrowningMmg),
            29 => Some(Self::_762x51mmM37BrowningMmg),
            30 => Some(Self::_556x45mmAresShrike556Lmg),
            31 => Some(Self::_556x45mmLsatLmg),
            32 => Some(Self::_556x45mmCmg1Lmg),
            33 => Some(Self::_556x45mmCmg2Lmg),
            34 => Some(Self::_556x45mmStoner63aLmg),
            35 => Some(Self::_556x45mmUltimax100Lmg),
            36 => Some(Self::_556x54mmBerettaAs7090Lmg),
            37 => Some(Self::_556x45mmCetmeAmeliLmg),
            38 => Some(Self::_556x45mmImiNegevLmg),
            39 => Some(Self::_556x45mmInsasLmg),
            40 => Some(Self::_556x45mmAugLmg),
            41 => Some(Self::_556x45mmAugHbarLmg),
            43 => Some(Self::_556x45mmHkMg4Lmg),
            44 => Some(Self::_556x45mmHk23Gr9Lmg),
            46 => Some(Self::_556x45mmM27IarSaw),
            47 => Some(Self::_556x45mmL86Lsw),
            48 => Some(Self::_556x45mmDaewooK3Lmg),
            49 => Some(Self::_556x45mmVectorMiniSsGpmg),
            50 => Some(Self::_762x51mmM60Gpmg),
            51 => Some(Self::_762x51mmM60e3Gpmg),
            52 => Some(Self::_762x51mmM60e4Gpmg),
            53 => Some(Self::_762x51mmM60e6Gpmg),
            55 => Some(Self::_762x51mmMark48Gmpg),
            58 => Some(Self::_762x51mmM240FnMag58Gpmg),
            59 => Some(Self::_762x51mmM240e4M240bGpmg),
            60 => Some(Self::_762x51mmM240e1M240dGpmg),
            61 => Some(Self::_762x51mmM240gGpmg),
            62 => Some(Self::_762x51mmM240e5M240hGpmg),
            63 => Some(Self::_762x51mmM240lGpmg),
            65 => Some(Self::_762x39mmKk62Lmg),
            70 => Some(Self::_762x51mmVectorSs77Gpmg),
            71 => Some(Self::_762x51mmSigMg7103Gpmg),
            72 => Some(Self::_762x51mmSterling762Gmpg),
            73 => Some(Self::_762x51mmSumitomoType62Gpmg),
            74 => Some(Self::_762x51mmDaewooK12Gpmg),
            75 => Some(Self::_762x51mmMg51Gpmg),
            76 => Some(Self::_762x51mmRheinmetallMg3),
            77 => Some(Self::_762x51mmRheinmetallMg3kws),
            80 => Some(Self::_762x51mmMg5Hk121Gpmg),
            81 => Some(Self::_762x51mmHk21Gpmg),
            85 => Some(Self::_762x51mmAa52Gpmp),
            86 => Some(Self::_762x51mmUkm2000Gpmg),
            88 => Some(Self::_762x54mmUkVz59Gpmg),
            89 => Some(Self::_792x57mmMg42Gpmg),
            100 => Some(Self::_127x99mmM2a1BrowningHmg),
            101 => Some(Self::_127x99mmM2hbBrowningHmg),
            102 => Some(Self::_127x99mmM2hbQcbBrowningHmg),
            105 => Some(Self::_127x99mmM85cHmg),
            108 => Some(Self::_127x99mmRheinmetallRmg50Hmg),
            110 => Some(Self::_127x99mmHk25Hmg),
            112 => Some(Self::_127x99mmCis50mg),
            120 => Some(Self::_545x39mmIp2Lmg),
            121 => Some(Self::_545x39mmNikonovLmg),
            122 => Some(Self::_545x39mmM74Rpk),
            125 => Some(Self::_762x39mmM43Rpk),
            126 => Some(Self::_762x39mmRpdSaw),
            127 => Some(Self::_762x39mmZastavaM72),
            128 => Some(Self::_762x39mmType81Lmg),
            135 => Some(Self::_762x51mmZastavaM77),
            140 => Some(Self::_762x54mmPkGpmg),
            141 => Some(Self::_762x54mmAek999Gpmp),
            142 => Some(Self::_762x54mmPechenegGpmg),
            143 => Some(Self::_762x54mmZastavaM84),
            144 => Some(Self::_762x54mmType67Gpmg),
            145 => Some(Self::_762x54mmType80Gpmg),
            146 => Some(Self::_762x54mmPkpGpmg),
            150 => Some(Self::_127x108mmNsvHmg),
            151 => Some(Self::_127x108mmKordHmg),
            152 => Some(Self::_127x108mmKpd127Hmg),
            153 => Some(Self::_127x108mmZastavaM02CoyotoeHmg),
            154 => Some(Self::_127x108mmZastavaM87),
            155 => Some(Self::_127x108mmType77Hmg),
            156 => Some(Self::_127x108mmW85Hmg),
            157 => Some(Self::_127x108mmType90Hmg),
            164 => Some(Self::_58x42mmQjy88Lmg),
            165 => Some(Self::_58x42mmQbb95Dbp87Lmg),
            166 => Some(Self::_556x45mmQbb951Lmg),
            170 => Some(Self::_68mmM250NextGenerationSquadWeapon),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::_556x45mmXm214MicrogunSixPak => "5.56x45mm XM214 Microgun Six-Pak",
            Self::_762x51mmM134Xm196Minigun => "7.62x51mm M134/XM196 Minigun",
            Self::_556x45mmM249FnMinimiSawLmg => "5.56x45mm M249/FN Minimi SAW/LMG",
            Self::_556x45mmFnMinimiMk3Lmg => "5.56x45mm FN Minimi Mk3 LMG",
            Self::_762x51mmFnMinimi762Mk3Gpmg => "7.62x51mm FN Minimi 7.62 Mk3 GPMG",
            Self::_762x63mmM1941Johnson => "7.62x63mm M1941 Johnson",
            Self::_762x63mmM1918Bar => "7.62x63mm M1918 BAR",
            Self::_762x51mmM1919a4Mk21Mod0BrowningMmg => "7.62x51mm M1919A4/Mk 21 Mod 0 Browning MMG",
            Self::_762x63mmM1919a6BrowningMmg => "7.62x63mm M1919A6 Browning MMG",
            Self::_762x51mmM37BrowningMmg => "7.62x51mm M37 Browning MMG",
            Self::_556x45mmAresShrike556Lmg => "5.56x45mm Ares Shrike 5.56 LMG",
            Self::_556x45mmLsatLmg => "5.56x45mm LSAT LMG",
            Self::_556x45mmCmg1Lmg => "5.56x45mm CMG-1 LMG",
            Self::_556x45mmCmg2Lmg => "5.56x45mm CMG-2 LMG",
            Self::_556x45mmStoner63aLmg => "5.56x45mm Stoner 63A LMG",
            Self::_556x45mmUltimax100Lmg => "5.56x45mm Ultimax 100 LMG",
            Self::_556x54mmBerettaAs7090Lmg => "5.56x54mm Beretta AS70/90 LMG",
            Self::_556x45mmCetmeAmeliLmg => "5.56x45mm CETME Ameli LMG",
            Self::_556x45mmImiNegevLmg => "5.56x45mm IMI Negev LMG",
            Self::_556x45mmInsasLmg => "5.56x45mm INSAS LMG",
            Self::_556x45mmAugLmg => "5.56x45mm AUG LMG",
            Self::_556x45mmAugHbarLmg => "5.56x45mm AUG HBAR LMG",
            Self::_556x45mmHkMg4Lmg => "5.56x45mm HK MG4 LMG",
            Self::_556x45mmHk23Gr9Lmg => "5.56x45mm HK23/GR-9 LMG",
            Self::_556x45mmM27IarSaw => "5.56x45mm M27 IAR SAW",
            Self::_556x45mmL86Lsw => "5.56x45mm L86 LSW",
            Self::_556x45mmDaewooK3Lmg => "5.56x45mm Daewoo K3 LMG",
            Self::_556x45mmVectorMiniSsGpmg => "5.56x45mm Vector Mini SS GPMG",
            Self::_762x51mmM60Gpmg => "7.62x51mm M60 GPMG",
            Self::_762x51mmM60e3Gpmg => "7.62x51mm M60E3 GPMG",
            Self::_762x51mmM60e4Gpmg => "7.62x51mm M60E4 GPMG",
            Self::_762x51mmM60e6Gpmg => "7.62x51mm M60E6 GPMG",
            Self::_762x51mmMark48Gmpg => "7.62x51mm Mark 48 GMPG",
            Self::_762x51mmM240FnMag58Gpmg => "7.62x51mm M240/FN MAG 58 GPMG",
            Self::_762x51mmM240e4M240bGpmg => "7.62x51mm M240E4/M240B GPMG",
            Self::_762x51mmM240e1M240dGpmg => "7.62x51mm M240E1/M240D GPMG",
            Self::_762x51mmM240gGpmg => "7.62x51mm M240G GPMG",
            Self::_762x51mmM240e5M240hGpmg => "7.62x51mm M240E5/M240H GPMG",
            Self::_762x51mmM240lGpmg => "7.62x51mm M240L GPMG",
            Self::_762x39mmKk62Lmg => "7.62x39mm Kk 62 LMG",
            Self::_762x51mmVectorSs77Gpmg => "7.62x51mm Vector SS-77 GPMG",
            Self::_762x51mmSigMg7103Gpmg => "7.62x51mm SIG MG 710-3 GPMG",
            Self::_762x51mmSterling762Gmpg => "7.62x51mm Sterling 7.62 GMPG",
            Self::_762x51mmSumitomoType62Gpmg => "7.62x51mm Sumitomo Type-62 GPMG",
            Self::_762x51mmDaewooK12Gpmg => "7.62x51mm Daewoo K12 GPMG",
            Self::_762x51mmMg51Gpmg => "7.62x51mm MG 51 GPMG",
            Self::_762x51mmRheinmetallMg3 => "7.62x51mm Rheinmetall MG 3",
            Self::_762x51mmRheinmetallMg3kws => "7.62x51mm Rheinmetall MG 3KWS",
            Self::_762x51mmMg5Hk121Gpmg => "7.62x51mm MG5/HK121 GPMG",
            Self::_762x51mmHk21Gpmg => "7.62x51mm HK21 GPMG",
            Self::_762x51mmAa52Gpmp => "7.62x51mm AA-52 GPMP",
            Self::_762x51mmUkm2000Gpmg => "7.62x51mm UKM-2000 GPMG",
            Self::_762x54mmUkVz59Gpmg => "7.62x54mm Uk vz. 59 GPMG",
            Self::_792x57mmMg42Gpmg => "7.92x57mm MG 42 GPMG",
            Self::_127x99mmM2a1BrowningHmg => "12.7x99mm M2A1 Browning HMG",
            Self::_127x99mmM2hbBrowningHmg => "12.7x99mm M2HB Browning HMG",
            Self::_127x99mmM2hbQcbBrowningHmg => "12.7x99mm M2HB-QCB Browning HMG",
            Self::_127x99mmM85cHmg => "12.7x99mm M85C HMG",
            Self::_127x99mmRheinmetallRmg50Hmg => "12.7x99mm Rheinmetall RMG.50 HMG",
            Self::_127x99mmHk25Hmg => "12.7x99mm HK25 HMG",
            Self::_127x99mmCis50mg => "12.7x99mm CIS 50MG",
            Self::_545x39mmIp2Lmg => "5.45x39mm IP-2 LMG",
            Self::_545x39mmNikonovLmg => "5.45x39mm Nikonov LMG",
            Self::_545x39mmM74Rpk => "5.45x39mm M74 RPK",
            Self::_762x39mmM43Rpk => "7.62x39mm M43 RPK",
            Self::_762x39mmRpdSaw => "7.62x39mm RPD SAW",
            Self::_762x39mmZastavaM72 => "7.62x39mm Zastava M72",
            Self::_762x39mmType81Lmg => "7.62x39mm Type-81 LMG",
            Self::_762x51mmZastavaM77 => "7.62x51mm Zastava M77",
            Self::_762x54mmPkGpmg => "7.62x54mm PK GPMG",
            Self::_762x54mmAek999Gpmp => "7.62x54mm AEK-999 GPMP",
            Self::_762x54mmPechenegGpmg => "7.62x54mm Pecheneg GPMG",
            Self::_762x54mmZastavaM84 => "7.62x54mm Zastava M84",
            Self::_762x54mmType67Gpmg => "7.62x54mm Type-67 GPMG",
            Self::_762x54mmType80Gpmg => "7.62x54mm Type-80 GPMG",
            Self::_762x54mmPkpGpmg => "7.62x54mm PKP GPMG",
            Self::_127x108mmNsvHmg => "12.7x108mm NSV HMG",
            Self::_127x108mmKordHmg => "12.7x108mm Kord HMG",
            Self::_127x108mmKpd127Hmg => "12.7x108mm KPD-12.7 HMG",
            Self::_127x108mmZastavaM02CoyotoeHmg => "12.7x108mm Zastava M02 Coyotoe HMG",
            Self::_127x108mmZastavaM87 => "12.7x108mm Zastava M87",
            Self::_127x108mmType77Hmg => "12.7x108mm Type-77 HMG",
            Self::_127x108mmW85Hmg => "12.7x108mm W85 HMG",
            Self::_127x108mmType90Hmg => "12.7x108mm Type-90 HMG",
            Self::_58x42mmQjy88Lmg => "5.8x42mm QJY-88 LMG",
            Self::_58x42mmQbb95Dbp87Lmg => "5.8x42mm QBB-95 DBP87 LMG",
            Self::_556x45mmQbb951Lmg => "5.56x45mm QBB-95-1 LMG",
            Self::_68mmM250NextGenerationSquadWeapon => "6.8mm M250 Next Generation Squad Weapon (NGSW)",
        }
    }
}


impl Marshal for LifeFormHumanSpecificMachineGuns {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificMachineGuns {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificMachineGuns {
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
        let original = LifeFormHumanSpecificMachineGuns::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificMachineGuns::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificMachineGuns::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificMachineGuns::Other);
    }
}
