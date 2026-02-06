use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Grenade Launchers [UID 515] (SISO-REF-010 uid 515)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificGrenadeLaunchers {
    #[default]
    Other = 0,
    _40x46mmArsenalUgglM1 = 1,
    _40x46mmArsenalMsgl = 2,
    _40mmVogArsenalMsgl = 3,
    _40x46mmArsenalUbglM16 = 4,
    _40x46mmArsenalUbglM8 = 5,
    _40x46mmArsenalUbglM7 = 6,
    _30mmBs1Tishina = 10,
    _40mmBts203 = 11,
    _40mmIndumilImc40 = 12,
    _40mmVogBg15 = 20,
    _40mmVogGp25Kostoyor = 21,
    _40mmVogGp30Obuvka = 22,
    _40mmVogGp34 = 23,
    _40mmVogRgm40Kastet = 24,
    _40mmVogRg6 = 25,
    _40x46mmCz805G1Ubgl = 26,
    _40x46mmM79 = 30,
    _40x46mmM203 = 31,
    _40x36mmM320 = 32,
    _40x46mmCis40Gl = 35,
    _40x46mmEagleGl = 36,
    _40x46mmHkAg36 = 37,
    _40x46mmHkAgCGlm = 38,
    _40x46mmHk69a1 = 39,
    _40x46mmBerettaGlx160 = 40,
    _40x46mmArdeUbgl = 41,
    _40x46mmXml148 = 42,
    _40x46mmChinaLakeGl = 43,
    _40x46mmHawkMm1 = 44,
    _25x40mmXm25Cdte = 50,
    _37mmMilkor3738LlStopper = 60,
    _40mmMilkor40Gl = 61,
    _40mmMilkorMgl = 62,
    _40x47mmPalladWz1974 = 65,
    _40x47mmPalladWz1983 = 66,
    Ugl200CanisterRwgl3 = 70,
    _20x30mmStDaewooK11 = 80,
    _30mmRgSh30Gl = 85,
    _35mmType91BreechLoadGl = 90,
    _40x53mmCzw40 = 95,
    _40x53mmUag40Agl = 96,
    _45mmDp64 = 100,
    _20x42mmNeopupPaw20 = 105,
    _68mmRpg75Mp = 110,
}

impl LifeFormHumanSpecificGrenadeLaunchers {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::_40x46mmArsenalUgglM1),
            2 => Some(Self::_40x46mmArsenalMsgl),
            3 => Some(Self::_40mmVogArsenalMsgl),
            4 => Some(Self::_40x46mmArsenalUbglM16),
            5 => Some(Self::_40x46mmArsenalUbglM8),
            6 => Some(Self::_40x46mmArsenalUbglM7),
            10 => Some(Self::_30mmBs1Tishina),
            11 => Some(Self::_40mmBts203),
            12 => Some(Self::_40mmIndumilImc40),
            20 => Some(Self::_40mmVogBg15),
            21 => Some(Self::_40mmVogGp25Kostoyor),
            22 => Some(Self::_40mmVogGp30Obuvka),
            23 => Some(Self::_40mmVogGp34),
            24 => Some(Self::_40mmVogRgm40Kastet),
            25 => Some(Self::_40mmVogRg6),
            26 => Some(Self::_40x46mmCz805G1Ubgl),
            30 => Some(Self::_40x46mmM79),
            31 => Some(Self::_40x46mmM203),
            32 => Some(Self::_40x36mmM320),
            35 => Some(Self::_40x46mmCis40Gl),
            36 => Some(Self::_40x46mmEagleGl),
            37 => Some(Self::_40x46mmHkAg36),
            38 => Some(Self::_40x46mmHkAgCGlm),
            39 => Some(Self::_40x46mmHk69a1),
            40 => Some(Self::_40x46mmBerettaGlx160),
            41 => Some(Self::_40x46mmArdeUbgl),
            42 => Some(Self::_40x46mmXml148),
            43 => Some(Self::_40x46mmChinaLakeGl),
            44 => Some(Self::_40x46mmHawkMm1),
            50 => Some(Self::_25x40mmXm25Cdte),
            60 => Some(Self::_37mmMilkor3738LlStopper),
            61 => Some(Self::_40mmMilkor40Gl),
            62 => Some(Self::_40mmMilkorMgl),
            65 => Some(Self::_40x47mmPalladWz1974),
            66 => Some(Self::_40x47mmPalladWz1983),
            70 => Some(Self::Ugl200CanisterRwgl3),
            80 => Some(Self::_20x30mmStDaewooK11),
            85 => Some(Self::_30mmRgSh30Gl),
            90 => Some(Self::_35mmType91BreechLoadGl),
            95 => Some(Self::_40x53mmCzw40),
            96 => Some(Self::_40x53mmUag40Agl),
            100 => Some(Self::_45mmDp64),
            105 => Some(Self::_20x42mmNeopupPaw20),
            110 => Some(Self::_68mmRpg75Mp),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::_40x46mmArsenalUgglM1 => "40x46mm Arsenal UGGL-M1",
            Self::_40x46mmArsenalMsgl => "40x46mm Arsenal MSGL",
            Self::_40mmVogArsenalMsgl => "40mm VOG Arsenal MSGL",
            Self::_40x46mmArsenalUbglM16 => "40x46mm Arsenal UBGL-M16",
            Self::_40x46mmArsenalUbglM8 => "40x46mm Arsenal UBGL-M8",
            Self::_40x46mmArsenalUbglM7 => "40x46mm Arsenal UBGL-M7",
            Self::_30mmBs1Tishina => "30mm BS-1 Tishina",
            Self::_40mmBts203 => "40mm BTS-203",
            Self::_40mmIndumilImc40 => "40mm Indumil IMC-40",
            Self::_40mmVogBg15 => "40mm VOG BG-15",
            Self::_40mmVogGp25Kostoyor => "40mm VOG GP-25 Kostoyor",
            Self::_40mmVogGp30Obuvka => "40mm VOG GP-30 Obuvka",
            Self::_40mmVogGp34 => "40mm VOG GP-34",
            Self::_40mmVogRgm40Kastet => "40mm VOG RGM-40 Kastet",
            Self::_40mmVogRg6 => "40mm VOG RG-6",
            Self::_40x46mmCz805G1Ubgl => "40x46mm CZ 805 G1 UBGL",
            Self::_40x46mmM79 => "40x46mm M79",
            Self::_40x46mmM203 => "40x46mm M203",
            Self::_40x36mmM320 => "40x36mm M320",
            Self::_40x46mmCis40Gl => "40x46mm CIS 40 GL",
            Self::_40x46mmEagleGl => "40x46mm EAGLE GL",
            Self::_40x46mmHkAg36 => "40x46mm HK AG36",
            Self::_40x46mmHkAgCGlm => "40x46mm HK AG-C/GLM",
            Self::_40x46mmHk69a1 => "40x46mm HK69A1",
            Self::_40x46mmBerettaGlx160 => "40x46mm Beretta GLX 160",
            Self::_40x46mmArdeUbgl => "40x46mm ARDE UBGL",
            Self::_40x46mmXml148 => "40x46mm XML148",
            Self::_40x46mmChinaLakeGl => "40x46mm China Lake GL",
            Self::_40x46mmHawkMm1 => "40x46mm Hawk MM-1",
            Self::_25x40mmXm25Cdte => "25x40mm XM25 CDTE",
            Self::_37mmMilkor3738LlStopper => "37mm Milkor37/38 LL Stopper",
            Self::_40mmMilkor40Gl => "40mm Milkor40 GL",
            Self::_40mmMilkorMgl => "40mm Milkor MGL",
            Self::_40x47mmPalladWz1974 => "40x47mm Pallad wz1974",
            Self::_40x47mmPalladWz1983 => "40x47mm Pallad wz1983",
            Self::Ugl200CanisterRwgl3 => "UGL 200 Canister RWGL-3",
            Self::_20x30mmStDaewooK11 => "20x30mm ST Daewoo K11",
            Self::_30mmRgSh30Gl => "30mm RGSh-30 GL",
            Self::_35mmType91BreechLoadGl => "35mm Type-91 BreechLoad GL",
            Self::_40x53mmCzw40 => "40x53mm CZW-40",
            Self::_40x53mmUag40Agl => "40x53mm UAG-40 AGL",
            Self::_45mmDp64 => "45mm DP-64",
            Self::_20x42mmNeopupPaw20 => "20x42mm Neopup PAW-20",
            Self::_68mmRpg75Mp => "68mm RPG-75-MP",
        }
    }
}


impl Marshal for LifeFormHumanSpecificGrenadeLaunchers {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificGrenadeLaunchers {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificGrenadeLaunchers {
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
        let original = LifeFormHumanSpecificGrenadeLaunchers::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificGrenadeLaunchers::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificGrenadeLaunchers::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificGrenadeLaunchers::Other);
    }
}
