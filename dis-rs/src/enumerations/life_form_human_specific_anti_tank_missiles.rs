use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Anti Tank Missiles [UID 519] (SISO-REF-010 uid 519)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificAntiTankMissiles {
    #[default]
    Other = 0,
    _120mmType64MatKam3 = 30,
    _153mmType79JyuMatKam9 = 31,
    _120mmType87ChuMat = 32,
    _140mmType01Lmat = 33,
    _140mmM47Dragon = 58,
    _140mmSaeghe12 = 59,
    _127mmFgm148Javelin = 60,
    _139mmFgm172Sraw = 63,
    _139mmFgm172bSrawMpv = 64,
    _152mmBgm71Tow = 68,
    _152mmOrevTowIi = 69,
    _120mmVickersVigilantClevite = 75,
    _110mmBantam = 80,
    _150mmRbs56Bill1 = 81,
    _150mmRbs562Bill2 = 82,
    _150mmRb57Nlaw = 83,
    _130mmSpikeSr = 85,
    _130mmSpikeMr = 86,
    _130mmSpikeLr = 87,
    _60mmMosquito = 95,
    _160mmSs10 = 98,
    _103mmMilan = 100,
    _115mmMilan2 = 101,
    _115mmMilan2t = 102,
    _115mmMilan3 = 103,
    _115mmMilanEr = 104,
    _136mmEryx = 105,
    _152mmEntac = 107,
    _125mmRaad = 110,
    _125mmIRaadT = 111,
    _152mmToophan = 112,
    _152mmToophan2 = 113,
    _152mmToophan5 = 114,
    _136mmBumbar = 120,
    _130mmShershenPk2 = 125,
    _152mmShershenQP2b = 126,
    _130mmMectronMss12 = 130,
    _120mmHj8 = 140,
    _120mmHj8a = 141,
    _120mmHj8b = 142,
    _120mmHj8c = 143,
    _120mmHj8d = 144,
    _120mmHj8e = 145,
    _120mmHj8f = 146,
    _120mmHj8fae = 147,
    _120mmHj8l = 148,
    _120mmHj8h = 149,
    _120mmHj8s = 150,
    _120mmBaktarShikan = 151,
    _120mmHj11 = 152,
    _152mmHj9a = 153,
    _135mmHj12RedArrow = 154,
    _125mmHj73Mclos = 155,
    _125mmHj73bSaclos = 156,
    _125mmHj73cSaclosEra = 157,
    _125mmAt3SaggerA9m14Malyutka = 170,
    _125mmAt3bSaggerB9m14mMalyutkaM = 171,
    _125mmAt3cSaggerC9m14pMalyutkaP = 172,
    _125mmAt3dSaggerD9m142Malyutka2 = 173,
    _125mmSusongPo = 174,
    _125mmAt3cPolk = 175,
    _125mmKunWu1 = 176,
    _125mmMaliutkaM2t = 177,
    _120mmAt4aSpigotA9m111Fagot = 178,
    _120mmAt4bSpigotB9m1112Fagot = 179,
    _120mmAt4cSpigotC9m111mFaktoriya = 180,
    _135mmAt5aSpandrel9m113Kronkurs = 181,
    _135mmAt5bSpandrel9m113mKronkursM = 182,
    _135mmTosan = 183,
    _94mmAt7Saxhorn9k115Metis = 184,
    _130mmAt13Saxhorn29k1152MetisM = 185,
    _152mmAt14Spriggan9m133Kornet = 186,
    _152mmDehlavie = 187,
    _102mmMathogo = 200,
}

impl LifeFormHumanSpecificAntiTankMissiles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            30 => Some(Self::_120mmType64MatKam3),
            31 => Some(Self::_153mmType79JyuMatKam9),
            32 => Some(Self::_120mmType87ChuMat),
            33 => Some(Self::_140mmType01Lmat),
            58 => Some(Self::_140mmM47Dragon),
            59 => Some(Self::_140mmSaeghe12),
            60 => Some(Self::_127mmFgm148Javelin),
            63 => Some(Self::_139mmFgm172Sraw),
            64 => Some(Self::_139mmFgm172bSrawMpv),
            68 => Some(Self::_152mmBgm71Tow),
            69 => Some(Self::_152mmOrevTowIi),
            75 => Some(Self::_120mmVickersVigilantClevite),
            80 => Some(Self::_110mmBantam),
            81 => Some(Self::_150mmRbs56Bill1),
            82 => Some(Self::_150mmRbs562Bill2),
            83 => Some(Self::_150mmRb57Nlaw),
            85 => Some(Self::_130mmSpikeSr),
            86 => Some(Self::_130mmSpikeMr),
            87 => Some(Self::_130mmSpikeLr),
            95 => Some(Self::_60mmMosquito),
            98 => Some(Self::_160mmSs10),
            100 => Some(Self::_103mmMilan),
            101 => Some(Self::_115mmMilan2),
            102 => Some(Self::_115mmMilan2t),
            103 => Some(Self::_115mmMilan3),
            104 => Some(Self::_115mmMilanEr),
            105 => Some(Self::_136mmEryx),
            107 => Some(Self::_152mmEntac),
            110 => Some(Self::_125mmRaad),
            111 => Some(Self::_125mmIRaadT),
            112 => Some(Self::_152mmToophan),
            113 => Some(Self::_152mmToophan2),
            114 => Some(Self::_152mmToophan5),
            120 => Some(Self::_136mmBumbar),
            125 => Some(Self::_130mmShershenPk2),
            126 => Some(Self::_152mmShershenQP2b),
            130 => Some(Self::_130mmMectronMss12),
            140 => Some(Self::_120mmHj8),
            141 => Some(Self::_120mmHj8a),
            142 => Some(Self::_120mmHj8b),
            143 => Some(Self::_120mmHj8c),
            144 => Some(Self::_120mmHj8d),
            145 => Some(Self::_120mmHj8e),
            146 => Some(Self::_120mmHj8f),
            147 => Some(Self::_120mmHj8fae),
            148 => Some(Self::_120mmHj8l),
            149 => Some(Self::_120mmHj8h),
            150 => Some(Self::_120mmHj8s),
            151 => Some(Self::_120mmBaktarShikan),
            152 => Some(Self::_120mmHj11),
            153 => Some(Self::_152mmHj9a),
            154 => Some(Self::_135mmHj12RedArrow),
            155 => Some(Self::_125mmHj73Mclos),
            156 => Some(Self::_125mmHj73bSaclos),
            157 => Some(Self::_125mmHj73cSaclosEra),
            170 => Some(Self::_125mmAt3SaggerA9m14Malyutka),
            171 => Some(Self::_125mmAt3bSaggerB9m14mMalyutkaM),
            172 => Some(Self::_125mmAt3cSaggerC9m14pMalyutkaP),
            173 => Some(Self::_125mmAt3dSaggerD9m142Malyutka2),
            174 => Some(Self::_125mmSusongPo),
            175 => Some(Self::_125mmAt3cPolk),
            176 => Some(Self::_125mmKunWu1),
            177 => Some(Self::_125mmMaliutkaM2t),
            178 => Some(Self::_120mmAt4aSpigotA9m111Fagot),
            179 => Some(Self::_120mmAt4bSpigotB9m1112Fagot),
            180 => Some(Self::_120mmAt4cSpigotC9m111mFaktoriya),
            181 => Some(Self::_135mmAt5aSpandrel9m113Kronkurs),
            182 => Some(Self::_135mmAt5bSpandrel9m113mKronkursM),
            183 => Some(Self::_135mmTosan),
            184 => Some(Self::_94mmAt7Saxhorn9k115Metis),
            185 => Some(Self::_130mmAt13Saxhorn29k1152MetisM),
            186 => Some(Self::_152mmAt14Spriggan9m133Kornet),
            187 => Some(Self::_152mmDehlavie),
            200 => Some(Self::_102mmMathogo),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::_120mmType64MatKam3 => "120mm Type 64 MAT KAM-3",
            Self::_153mmType79JyuMatKam9 => "153mm Type 79 Jyu-MAT KAM-9",
            Self::_120mmType87ChuMat => "120mm Type 87 Chu-MAT",
            Self::_140mmType01Lmat => "140mm Type 01 LMAT",
            Self::_140mmM47Dragon => "140mm M47 Dragon",
            Self::_140mmSaeghe12 => "140mm Saeghe 1-2",
            Self::_127mmFgm148Javelin => "127mm FGM-148 Javelin",
            Self::_139mmFgm172Sraw => "139mm FGM-172 SRAW",
            Self::_139mmFgm172bSrawMpv => "139mm FGM-172B SRAW-MPV",
            Self::_152mmBgm71Tow => "152mm BGM-71 TOW",
            Self::_152mmOrevTowIi => "152mm Orev TOW II",
            Self::_120mmVickersVigilantClevite => "120mm Vickers Vigilant / Clevite",
            Self::_110mmBantam => "110mm Bantam (Rb 53)",
            Self::_150mmRbs56Bill1 => "150mm RBS-56 BILL 1",
            Self::_150mmRbs562Bill2 => "150mm RBS-56-2 BILL 2",
            Self::_150mmRb57Nlaw => "150mm RB-57 NLAW (MBT-LAW)",
            Self::_130mmSpikeSr => "130mm Spike SR",
            Self::_130mmSpikeMr => "130mm Spike MR (CLU)",
            Self::_130mmSpikeLr => "130mm Spike LR (CLU)",
            Self::_60mmMosquito => "60mm Mosquito",
            Self::_160mmSs10 => "160mm SS.10",
            Self::_103mmMilan => "103mm MILAN",
            Self::_115mmMilan2 => "115mm MILAN 2",
            Self::_115mmMilan2t => "115mm MILAN 2T",
            Self::_115mmMilan3 => "115mm MILAN 3",
            Self::_115mmMilanEr => "115mm MILAN ER",
            Self::_136mmEryx => "136mm ERYX",
            Self::_152mmEntac => "152mm Entac",
            Self::_125mmRaad => "125mm RAAD",
            Self::_125mmIRaadT => "125mm I-RAAD-T",
            Self::_152mmToophan => "152mm Toophan",
            Self::_152mmToophan2 => "152mm Toophan 2",
            Self::_152mmToophan5 => "152mm Toophan 5",
            Self::_136mmBumbar => "136mm Bumbar",
            Self::_130mmShershenPk2 => "130mm Shershen PK-2",
            Self::_152mmShershenQP2b => "152mm Shershen-Q P-2B",
            Self::_130mmMectronMss12 => "130mm Mectron MSS-1.2",
            Self::_120mmHj8 => "120mm HJ-8",
            Self::_120mmHj8a => "120mm HJ-8A",
            Self::_120mmHj8b => "120mm HJ-8B",
            Self::_120mmHj8c => "120mm HJ-8C",
            Self::_120mmHj8d => "120mm HJ-8D",
            Self::_120mmHj8e => "120mm HJ-8E",
            Self::_120mmHj8f => "120mm HJ-8F",
            Self::_120mmHj8fae => "120mm HJ-8FAE",
            Self::_120mmHj8l => "120mm HJ-8L",
            Self::_120mmHj8h => "120mm HJ-8H",
            Self::_120mmHj8s => "120mm HJ-8S",
            Self::_120mmBaktarShikan => "120mm Baktar-Shikan",
            Self::_120mmHj11 => "120mm HJ-11 (AFT-11)",
            Self::_152mmHj9a => "152mm HJ-9A",
            Self::_135mmHj12RedArrow => "135mm HJ-12 Red Arrow",
            Self::_125mmHj73Mclos => "125mm HJ-73 MCLOS",
            Self::_125mmHj73bSaclos => "125mm HJ-73B SACLOS",
            Self::_125mmHj73cSaclosEra => "125mm HJ-73C SACLOS ERA",
            Self::_125mmAt3SaggerA9m14Malyutka => "125mm AT-3 Sagger A/9M14 Malyutka",
            Self::_125mmAt3bSaggerB9m14mMalyutkaM => "125mm AT-3B Sagger B/9M14M Malyutka-M",
            Self::_125mmAt3cSaggerC9m14pMalyutkaP => "125mm AT-3C Sagger C/9M14P Malyutka-P",
            Self::_125mmAt3dSaggerD9m142Malyutka2 => "125mm AT-3D Sagger D/9M14-2 Malyutka-2",
            Self::_125mmSusongPo => "125mm Susong-Po",
            Self::_125mmAt3cPolk => "125mm AT-3C POLK",
            Self::_125mmKunWu1 => "125mm Kun Wu 1",
            Self::_125mmMaliutkaM2t => "125mm Maliutka M2T",
            Self::_120mmAt4aSpigotA9m111Fagot => "120mm AT-4A Spigot A/9M111 Fagot",
            Self::_120mmAt4bSpigotB9m1112Fagot => "120mm AT-4B Spigot B/9M111-2 Fagot",
            Self::_120mmAt4cSpigotC9m111mFaktoriya => "120mm AT-4C Spigot C/9M111M Faktoriya",
            Self::_135mmAt5aSpandrel9m113Kronkurs => "135mm AT-5A Spandrel/9M113 Kronkurs",
            Self::_135mmAt5bSpandrel9m113mKronkursM => "135mm AT-5B Spandrel/9M113M Kronkurs-M",
            Self::_135mmTosan => "135mm Tosan",
            Self::_94mmAt7Saxhorn9k115Metis => "94mm AT-7 Saxhorn/9K115 Metis",
            Self::_130mmAt13Saxhorn29k1152MetisM => "130mm AT-13 Saxhorn-2/9K115-2 Metis-M",
            Self::_152mmAt14Spriggan9m133Kornet => "152mm AT-14 Spriggan/9M133 Kornet",
            Self::_152mmDehlavie => "152mm Dehlavie",
            Self::_102mmMathogo => "102mm Mathogo",
        }
    }
}


impl Marshal for LifeFormHumanSpecificAntiTankMissiles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificAntiTankMissiles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificAntiTankMissiles {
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
        let original = LifeFormHumanSpecificAntiTankMissiles::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificAntiTankMissiles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificAntiTankMissiles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificAntiTankMissiles::Other);
    }
}
