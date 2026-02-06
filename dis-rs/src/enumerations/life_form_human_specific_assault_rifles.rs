use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Assault Rifles [UID 474] (SISO-REF-010 uid 474)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificAssaultRifles {
    #[default]
    Other = 0,
    _45mmInterdynamicsMkr = 1,
    _545mmAk74 = 10,
    _545mmAks74 = 11,
    _545mmAk74m = 12,
    _545mmKbkWz1988Tantal = 13,
    _545mmFort221 = 14,
    _545mm556mm762mmIpiMalyuk = 20,
    _556mmAk101 = 30,
    _556mmDiemacoC7 = 31,
    _556mmColtCanadaC8Carbine = 32,
    _556mmGiatFamasG2 = 33,
    _556mmFnFnc = 34,
    _556mmHkG36 = 35,
    _556mmImiGalil = 36,
    _556mmInsas = 37,
    _556mmDaewooK1 = 38,
    _556mmDaewooK2 = 39,
    _556mmM16a1 = 40,
    _556mmM16a2A3A4 = 41,
    _556mmColtM4 = 42,
    _556mmColtM4SpecialOperationsPeculiarModification = 43,
    _556mmRugerMini14 = 44,
    _556mmEnfieldSa80a2 = 45,
    _556mmPindadSs1V1 = 46,
    _556mmPindadSs1V2 = 47,
    _556mmPindadSs1V3 = 48,
    _556mmSteyrAugA1 = 49,
    _556mmT65 = 50,
    _556mmT91 = 51,
    _556mmTavorTar21 = 52,
    _556mmTypeCqM311 = 53,
    _556mmDaewooK11 = 54,
    _556mmAusteyrF88 = 55,
    _556mmAusteyrF88Gla = 56,
    _556mmAusteyrF88SA1 = 57,
    _556mmAusteyrF88SA2 = 58,
    _556mmAusteyrF88C = 59,
    _556mmAusteyrF88SA1c = 60,
    _556mmAusteyrF88SA1Ltr = 61,
    _556mmAusteyrEf88 = 62,
    _556mmBushmasterXm15 = 63,
    _556mmHk416 = 64,
    _556mmF90 = 65,
    _556mmF902 = 66,
    _556mmF90m = 67,
    _556mmF90m2 = 68,
    _556mmF90cqb = 69,
    _556mmMk17ScarL = 70,
    _556mmCz805Bren = 71,
    _556mmFort224 = 72,
    _556mmFort227 = 73,
    _556mmZbroyarUar15 = 74,
    _556mmZbroyarZ15 = 75,
    _556mm762mmCzBren2 = 76,
    _58mmQbz95 = 100,
    _762mmAk103 = 110,
    _762mmAk104 = 111,
    _762mmAk47 = 112,
    _762mmAkm = 113,
    _762mmAks47 = 114,
    _762mmHkG3a3 = 115,
    _762mmImiGalil = 116,
    _762mmKls = 117,
    _762mmSks = 118,
    _762mmType56 = 119,
    _762mmType6368 = 120,
    _762mmType81 = 121,
    _762mmMk17ScarH = 122,
    _762mmFort228 = 123,
    _762mmFort229 = 124,
    _762mmZbroyarZ008 = 125,
    _762mmZbroyarZ10 = 126,
    _762mmMayakMz10 = 127,
    _762mmStilettoSystemsStl016300Winchester = 128,
    _762mmCzBren2Br = 129,
    _762mmSaVz58P = 130,
    _762mmSaVz58V = 131,
    _68mmM7NextGenerationSquadWeapon = 150,
    _8mmLebelM16 = 240,
}

impl LifeFormHumanSpecificAssaultRifles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::_45mmInterdynamicsMkr),
            10 => Some(Self::_545mmAk74),
            11 => Some(Self::_545mmAks74),
            12 => Some(Self::_545mmAk74m),
            13 => Some(Self::_545mmKbkWz1988Tantal),
            14 => Some(Self::_545mmFort221),
            20 => Some(Self::_545mm556mm762mmIpiMalyuk),
            30 => Some(Self::_556mmAk101),
            31 => Some(Self::_556mmDiemacoC7),
            32 => Some(Self::_556mmColtCanadaC8Carbine),
            33 => Some(Self::_556mmGiatFamasG2),
            34 => Some(Self::_556mmFnFnc),
            35 => Some(Self::_556mmHkG36),
            36 => Some(Self::_556mmImiGalil),
            37 => Some(Self::_556mmInsas),
            38 => Some(Self::_556mmDaewooK1),
            39 => Some(Self::_556mmDaewooK2),
            40 => Some(Self::_556mmM16a1),
            41 => Some(Self::_556mmM16a2A3A4),
            42 => Some(Self::_556mmColtM4),
            43 => Some(Self::_556mmColtM4SpecialOperationsPeculiarModification),
            44 => Some(Self::_556mmRugerMini14),
            45 => Some(Self::_556mmEnfieldSa80a2),
            46 => Some(Self::_556mmPindadSs1V1),
            47 => Some(Self::_556mmPindadSs1V2),
            48 => Some(Self::_556mmPindadSs1V3),
            49 => Some(Self::_556mmSteyrAugA1),
            50 => Some(Self::_556mmT65),
            51 => Some(Self::_556mmT91),
            52 => Some(Self::_556mmTavorTar21),
            53 => Some(Self::_556mmTypeCqM311),
            54 => Some(Self::_556mmDaewooK11),
            55 => Some(Self::_556mmAusteyrF88),
            56 => Some(Self::_556mmAusteyrF88Gla),
            57 => Some(Self::_556mmAusteyrF88SA1),
            58 => Some(Self::_556mmAusteyrF88SA2),
            59 => Some(Self::_556mmAusteyrF88C),
            60 => Some(Self::_556mmAusteyrF88SA1c),
            61 => Some(Self::_556mmAusteyrF88SA1Ltr),
            62 => Some(Self::_556mmAusteyrEf88),
            63 => Some(Self::_556mmBushmasterXm15),
            64 => Some(Self::_556mmHk416),
            65 => Some(Self::_556mmF90),
            66 => Some(Self::_556mmF902),
            67 => Some(Self::_556mmF90m),
            68 => Some(Self::_556mmF90m2),
            69 => Some(Self::_556mmF90cqb),
            70 => Some(Self::_556mmMk17ScarL),
            71 => Some(Self::_556mmCz805Bren),
            72 => Some(Self::_556mmFort224),
            73 => Some(Self::_556mmFort227),
            74 => Some(Self::_556mmZbroyarUar15),
            75 => Some(Self::_556mmZbroyarZ15),
            76 => Some(Self::_556mm762mmCzBren2),
            100 => Some(Self::_58mmQbz95),
            110 => Some(Self::_762mmAk103),
            111 => Some(Self::_762mmAk104),
            112 => Some(Self::_762mmAk47),
            113 => Some(Self::_762mmAkm),
            114 => Some(Self::_762mmAks47),
            115 => Some(Self::_762mmHkG3a3),
            116 => Some(Self::_762mmImiGalil),
            117 => Some(Self::_762mmKls),
            118 => Some(Self::_762mmSks),
            119 => Some(Self::_762mmType56),
            120 => Some(Self::_762mmType6368),
            121 => Some(Self::_762mmType81),
            122 => Some(Self::_762mmMk17ScarH),
            123 => Some(Self::_762mmFort228),
            124 => Some(Self::_762mmFort229),
            125 => Some(Self::_762mmZbroyarZ008),
            126 => Some(Self::_762mmZbroyarZ10),
            127 => Some(Self::_762mmMayakMz10),
            128 => Some(Self::_762mmStilettoSystemsStl016300Winchester),
            129 => Some(Self::_762mmCzBren2Br),
            130 => Some(Self::_762mmSaVz58P),
            131 => Some(Self::_762mmSaVz58V),
            150 => Some(Self::_68mmM7NextGenerationSquadWeapon),
            240 => Some(Self::_8mmLebelM16),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::_45mmInterdynamicsMkr => "4.5mm Interdynamics MKR",
            Self::_545mmAk74 => "5.45mm AK-74",
            Self::_545mmAks74 => "5.45mm AKS-74",
            Self::_545mmAk74m => "5.45mm AK-74M",
            Self::_545mmKbkWz1988Tantal => "5.45mm Kbk wz. 1988 Tantal",
            Self::_545mmFort221 => "5.45mm Fort-221",
            Self::_545mm556mm762mmIpiMalyuk => "5.45mm/5.56mm/7.62mm IPI Malyuk",
            Self::_556mmAk101 => "5.56mm AK-101",
            Self::_556mmDiemacoC7 => "5.56mm Diemaco C7",
            Self::_556mmColtCanadaC8Carbine => "5.56mm Colt Canada C8 Carbine",
            Self::_556mmGiatFamasG2 => "5.56mm GIAT FAMAS G2",
            Self::_556mmFnFnc => "5.56mm FN FNC",
            Self::_556mmHkG36 => "5.56mm HK G36",
            Self::_556mmImiGalil => "5.56mm IMI Galil",
            Self::_556mmInsas => "5.56mm INSAS",
            Self::_556mmDaewooK1 => "5.56mm Daewoo K1",
            Self::_556mmDaewooK2 => "5.56mm Daewoo K2",
            Self::_556mmM16a1 => "5.56mm M16A1",
            Self::_556mmM16a2A3A4 => "5.56mm M16A2/A3/A4",
            Self::_556mmColtM4 => "5.56mm Colt M4",
            Self::_556mmColtM4SpecialOperationsPeculiarModification => "5.56mm Colt M4 Special Operations Peculiar Modification (SOPMOD)",
            Self::_556mmRugerMini14 => "5.56mm Ruger Mini-14",
            Self::_556mmEnfieldSa80a2 => "5.56mm Enfield SA-80A2",
            Self::_556mmPindadSs1V1 => "5.56mm Pindad SS1 V1",
            Self::_556mmPindadSs1V2 => "5.56mm Pindad SS1 V2",
            Self::_556mmPindadSs1V3 => "5.56mm Pindad SS1 V3",
            Self::_556mmSteyrAugA1 => "5.56mm Steyr AUG A1",
            Self::_556mmT65 => "5.56mm T65",
            Self::_556mmT91 => "5.56mm T91",
            Self::_556mmTavorTar21 => "5.56mm Tavor TAR-21",
            Self::_556mmTypeCqM311 => "5.56mm Type CQ / M311",
            Self::_556mmDaewooK11 => "5.56mm Daewoo K11",
            Self::_556mmAusteyrF88 => "5.56mm Austeyr F88",
            Self::_556mmAusteyrF88Gla => "5.56mm Austeyr F88-GLA",
            Self::_556mmAusteyrF88SA1 => "5.56mm Austeyr F88-S-A1",
            Self::_556mmAusteyrF88SA2 => "5.56mm Austeyr F88-S-A2",
            Self::_556mmAusteyrF88C => "5.56mm Austeyr F88-C",
            Self::_556mmAusteyrF88SA1c => "5.56mm Austeyr F88-S-A1C",
            Self::_556mmAusteyrF88SA1Ltr => "5.56mm Austeyr F88-S-A1 LTR",
            Self::_556mmAusteyrEf88 => "5.56mm Austeyr EF88",
            Self::_556mmBushmasterXm15 => "5.56mm Bushmaster XM15",
            Self::_556mmHk416 => "5.56mm HK416",
            Self::_556mmF90 => "5.56mm F90",
            Self::_556mmF902 => "5.56mm F90(G)",
            Self::_556mmF90m => "5.56mm F90M",
            Self::_556mmF90m2 => "5.56mm F90M(G)",
            Self::_556mmF90cqb => "5.56mm F90CQB",
            Self::_556mmMk17ScarL => "5.56mm MK17 SCAR-L",
            Self::_556mmCz805Bren => "5.56mm CZ 805 BREN",
            Self::_556mmFort224 => "5.56mm Fort-224",
            Self::_556mmFort227 => "5.56mm Fort-227",
            Self::_556mmZbroyarUar15 => "5.56mm Zbroyar UAR-15",
            Self::_556mmZbroyarZ15 => "5.56mm Zbroyar Z-15",
            Self::_556mm762mmCzBren2 => "5.56mm/7.62mm CZ BREN 2",
            Self::_58mmQbz95 => "5.8mm QBZ-95 (Type 95)",
            Self::_762mmAk103 => "7.62mm AK-103",
            Self::_762mmAk104 => "7.62mm AK-104",
            Self::_762mmAk47 => "7.62mm AK-47",
            Self::_762mmAkm => "7.62mm AKM",
            Self::_762mmAks47 => "7.62mm AKS-47",
            Self::_762mmHkG3a3 => "7.62mm HK G3A3",
            Self::_762mmImiGalil => "7.62mm IMI Galil",
            Self::_762mmKls => "7.62mm KLS",
            Self::_762mmSks => "7.62mm SKS",
            Self::_762mmType56 => "7.62mm Type 56",
            Self::_762mmType6368 => "7.62mm Type 63/68",
            Self::_762mmType81 => "7.62mm Type 81",
            Self::_762mmMk17ScarH => "7.62mm MK17 SCAR-H",
            Self::_762mmFort228 => "7.62mm Fort-228",
            Self::_762mmFort229 => "7.62mm Fort-229",
            Self::_762mmZbroyarZ008 => "7.62mm Zbroyar Z-008 (non-sniper variant)",
            Self::_762mmZbroyarZ10 => "7.62mm Zbroyar Z-10",
            Self::_762mmMayakMz10 => "7.62mm Mayak MZ-10",
            Self::_762mmStilettoSystemsStl016300Winchester => "7.62mm Stiletto Systems STL-016 .300 Winchester",
            Self::_762mmCzBren2Br => "7.62mm CZ BREN 2 BR",
            Self::_762mmSaVz58P => "7.62mm Sa vz. 58 P",
            Self::_762mmSaVz58V => "7.62mm Sa vz. 58 V",
            Self::_68mmM7NextGenerationSquadWeapon => "6.8mm M7 Next Generation Squad Weapon (NGSW)",
            Self::_8mmLebelM16 => "8mm Lebel M16",
        }
    }
}


impl Marshal for LifeFormHumanSpecificAssaultRifles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificAssaultRifles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificAssaultRifles {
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
        let original = LifeFormHumanSpecificAssaultRifles::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificAssaultRifles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificAssaultRifles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificAssaultRifles::Other);
    }
}
