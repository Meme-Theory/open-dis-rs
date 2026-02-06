use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Hand Guns [UID 513] (SISO-REF-010 uid 513)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificHandGuns {
    #[default]
    Other = 0,
    _545mmPsm = 1,
    _58mmNorincoQsz92 = 10,
    _9mmMk3Slp = 30,
    _9mmBeretta92s92fs = 31,
    _9mmHAndKUsp = 32,
    _9mmStechkinAps = 33,
    _9mmMakarovPm = 34,
    _9mmSmithAndWessonSd = 35,
    _9mmGlock17 = 36,
    _9mmSigSauerM17 = 37,
    _9mmSigPro = 38,
    _9mmSmithAndWessonSw1911 = 39,
    _9mmSmithAndWesson5900Series = 40,
    _45CalM1911 = 41,
    _9mmCz75 = 42,
    _9mmCz82 = 43,
    _9mmNorincoQsz92 = 44,
    _9mmCzP10C = 45,
    _907mmRugerGp100 = 50,
    _10mmGlock20 = 60,
    _9mmFort12 = 70,
    _9mmFort14tp = 71,
    _9mmFort17 = 72,
    _9mmFort21 = 73,
    _127mmNorincoNp762 = 80,
}

impl LifeFormHumanSpecificHandGuns {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::_545mmPsm),
            10 => Some(Self::_58mmNorincoQsz92),
            30 => Some(Self::_9mmMk3Slp),
            31 => Some(Self::_9mmBeretta92s92fs),
            32 => Some(Self::_9mmHAndKUsp),
            33 => Some(Self::_9mmStechkinAps),
            34 => Some(Self::_9mmMakarovPm),
            35 => Some(Self::_9mmSmithAndWessonSd),
            36 => Some(Self::_9mmGlock17),
            37 => Some(Self::_9mmSigSauerM17),
            38 => Some(Self::_9mmSigPro),
            39 => Some(Self::_9mmSmithAndWessonSw1911),
            40 => Some(Self::_9mmSmithAndWesson5900Series),
            41 => Some(Self::_45CalM1911),
            42 => Some(Self::_9mmCz75),
            43 => Some(Self::_9mmCz82),
            44 => Some(Self::_9mmNorincoQsz92),
            45 => Some(Self::_9mmCzP10C),
            50 => Some(Self::_907mmRugerGp100),
            60 => Some(Self::_10mmGlock20),
            70 => Some(Self::_9mmFort12),
            71 => Some(Self::_9mmFort14tp),
            72 => Some(Self::_9mmFort17),
            73 => Some(Self::_9mmFort21),
            80 => Some(Self::_127mmNorincoNp762),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::_545mmPsm => "5.45mm PSM",
            Self::_58mmNorincoQsz92 => "5.8mm Norinco QSZ-92",
            Self::_9mmMk3Slp => "9mm MK3 SLP",
            Self::_9mmBeretta92s92fs => "9mm Beretta 92S/92FS (M9)",
            Self::_9mmHAndKUsp => "9mm H&K USP",
            Self::_9mmStechkinAps => "9mm Stechkin APS",
            Self::_9mmMakarovPm => "9mm Makarov PM",
            Self::_9mmSmithAndWessonSd => "9mm Smith and Wesson SD (Sigma)",
            Self::_9mmGlock17 => "9mm Glock 17",
            Self::_9mmSigSauerM17 => "9mm SIG Sauer M17",
            Self::_9mmSigPro => "9mm SIG Pro",
            Self::_9mmSmithAndWessonSw1911 => "9mm Smith and Wesson SW1911",
            Self::_9mmSmithAndWesson5900Series => "9mm Smith and Wesson 5900-series",
            Self::_45CalM1911 => ".45 Cal M1911",
            Self::_9mmCz75 => "9mm CZ 75",
            Self::_9mmCz82 => "9mm CZ 82",
            Self::_9mmNorincoQsz92 => "9mm Norinco QSZ-92 (CF-98)",
            Self::_9mmCzP10C => "9mm CZ P-10 C",
            Self::_907mmRugerGp100 => "9.07mm Ruger GP 100",
            Self::_10mmGlock20 => "10mm Glock 20",
            Self::_9mmFort12 => "9mm Fort-12",
            Self::_9mmFort14tp => "9mm Fort-14TP",
            Self::_9mmFort17 => "9mm Fort-17",
            Self::_9mmFort21 => "9mm Fort-21",
            Self::_127mmNorincoNp762 => "12.7mm Norinco NP762 (PX-3)",
        }
    }
}


impl Marshal for LifeFormHumanSpecificHandGuns {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificHandGuns {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificHandGuns {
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
        let original = LifeFormHumanSpecificHandGuns::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificHandGuns::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificHandGuns::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificHandGuns::Other);
    }
}
