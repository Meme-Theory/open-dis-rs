use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Man-Portable Air Defense System [UID 520] (SISO-REF-010 uid 520)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificManPortableAirDefenseSystem {
    #[default]
    Other = 0,
    _70mmFim43Redeye = 1,
    _70mmFim92Stinger = 2,
    _76mmBlowpipe = 10,
    _76mmStarburst = 11,
    _130mmStarstreakHvm = 12,
    _90mmMistral = 15,
    _72mm9k32mStrela2 = 20,
    _72mm9k36Strela3 = 21,
    _72mm9k38Igla = 22,
    _72mm9k310IglaM = 23,
    _72mm9k333Verba = 24,
    _72mm9k338IglaS = 25,
    _72mm9k32mStrela2m = 26,
    _72mmPpzrPiorun = 27,
    _72mmHn5HongYing5 = 30,
    _72mmCsa7 = 31,
    _72mmCsa8 = 32,
    _90mmQw3 = 33,
    _72mmCsa10 = 34,
    _72mmCsa11 = 35,
    _72mmCsa14 = 36,
    _71mmMisagh1 = 45,
    _71mmMisagh2 = 46,
    _80mmType91KinSam = 50,
    _80mmKpSamShunGung = 55,
    _106mmRbs70 = 60,
}

impl LifeFormHumanSpecificManPortableAirDefenseSystem {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::_70mmFim43Redeye),
            2 => Some(Self::_70mmFim92Stinger),
            10 => Some(Self::_76mmBlowpipe),
            11 => Some(Self::_76mmStarburst),
            12 => Some(Self::_130mmStarstreakHvm),
            15 => Some(Self::_90mmMistral),
            20 => Some(Self::_72mm9k32mStrela2),
            21 => Some(Self::_72mm9k36Strela3),
            22 => Some(Self::_72mm9k38Igla),
            23 => Some(Self::_72mm9k310IglaM),
            24 => Some(Self::_72mm9k333Verba),
            25 => Some(Self::_72mm9k338IglaS),
            26 => Some(Self::_72mm9k32mStrela2m),
            27 => Some(Self::_72mmPpzrPiorun),
            30 => Some(Self::_72mmHn5HongYing5),
            31 => Some(Self::_72mmCsa7),
            32 => Some(Self::_72mmCsa8),
            33 => Some(Self::_90mmQw3),
            34 => Some(Self::_72mmCsa10),
            35 => Some(Self::_72mmCsa11),
            36 => Some(Self::_72mmCsa14),
            45 => Some(Self::_71mmMisagh1),
            46 => Some(Self::_71mmMisagh2),
            50 => Some(Self::_80mmType91KinSam),
            55 => Some(Self::_80mmKpSamShunGung),
            60 => Some(Self::_106mmRbs70),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::_70mmFim43Redeye => "70mm FIM-43 Redeye",
            Self::_70mmFim92Stinger => "70mm FIM-92 Stinger",
            Self::_76mmBlowpipe => "76mm Blowpipe",
            Self::_76mmStarburst => "76mm Starburst (Javelin S-15)",
            Self::_130mmStarstreakHvm => "130mm Starstreak HVM",
            Self::_90mmMistral => "90mm Mistral",
            Self::_72mm9k32mStrela2 => "72mm 9K32M Strela-2 (SA-7)",
            Self::_72mm9k36Strela3 => "72mm 9K36 Strela-3 (SA-14)",
            Self::_72mm9k38Igla => "72mm 9K38 Igla (SA-18)",
            Self::_72mm9k310IglaM => "72mm 9K310 Igla-M (SA-16)",
            Self::_72mm9k333Verba => "72mm 9K333 Verba (SA-29)",
            Self::_72mm9k338IglaS => "72mm 9K338 Igla-S (SA-24 Grinch)",
            Self::_72mm9k32mStrela2m => "72mm 9K32M Strela-2M (SA-7B)",
            Self::_72mmPpzrPiorun => "72mm PPZR Piorun (Grom-M)",
            Self::_72mmHn5HongYing5 => "72mm HN-5 Hong-Ying-5",
            Self::_72mmCsa7 => "72mm CSA-7 (QW-1, Vanguard)",
            Self::_72mmCsa8 => "72mm CSA-8 (QW-2)",
            Self::_90mmQw3 => "90mm QW-3",
            Self::_72mmCsa10 => "72mm CSA-10 (FN-6)",
            Self::_72mmCsa11 => "72mm CSA-11 (QW-18)",
            Self::_72mmCsa14 => "72mm CSA-14 (FN-16)",
            Self::_71mmMisagh1 => "71mm Misagh-1",
            Self::_71mmMisagh2 => "71mm Misagh-2",
            Self::_80mmType91KinSam => "80mm Type-91 Kin-SAM",
            Self::_80mmKpSamShunGung => "80mm KP-SAM Shun-Gung (Chiron)",
            Self::_106mmRbs70 => "106mm RBS-70",
        }
    }
}


impl Marshal for LifeFormHumanSpecificManPortableAirDefenseSystem {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificManPortableAirDefenseSystem {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificManPortableAirDefenseSystem {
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
        let original = LifeFormHumanSpecificManPortableAirDefenseSystem::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificManPortableAirDefenseSystem::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificManPortableAirDefenseSystem::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificManPortableAirDefenseSystem::Other);
    }
}
