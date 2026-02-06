use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Recoilless Rifles [UID 521] (SISO-REF-010 uid 521)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificRecoillessRifles {
    #[default]
    Other = 0,
    _84mmM136At4Cs = 15,
    _57mmM18Rr = 20,
    _75mmM20Rr = 21,
    _120mmM28DavyCrockett = 22,
    _155mmM29DavyCrockett = 23,
    _106mmM40RecoillessRifle = 24,
    _82mmM60Rr = 25,
    _90mmM67Rr = 26,
    _84mmM1CarlGustav = 30,
    _84mmM2CarlGustav = 31,
    _84mmM3CarlGustav = 32,
    _84mmM4CarlGustav = 33,
    _74mmPansarskottM68Miniman = 35,
    _84mmAlac = 40,
    _82mmB10Rr = 45,
    _107mmB11Rr = 46,
    _80mmBredaFolgore = 50,
    _120mmBatRr = 55,
    _73mmSpg9Kopye = 60,
    _88mmRcl345in = 65,
    _90mmPvpj110 = 70,
    _50mmJagdfaust = 75,
    _30mmRheinmetallRmk30 = 80,
    _90mmMatadorMp = 85,
    _90mmMatadorWb = 86,
    _90mmMatadorAs = 87,
    _60mmRgw60 = 88,
    _88mm55S55Raikka = 90,
    _95mm95S5861 = 91,
    _73mmLg40 = 95,
    _105mmLg40 = 96,
    _105mmLg42 = 97,
}

impl LifeFormHumanSpecificRecoillessRifles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            15 => Some(Self::_84mmM136At4Cs),
            20 => Some(Self::_57mmM18Rr),
            21 => Some(Self::_75mmM20Rr),
            22 => Some(Self::_120mmM28DavyCrockett),
            23 => Some(Self::_155mmM29DavyCrockett),
            24 => Some(Self::_106mmM40RecoillessRifle),
            25 => Some(Self::_82mmM60Rr),
            26 => Some(Self::_90mmM67Rr),
            30 => Some(Self::_84mmM1CarlGustav),
            31 => Some(Self::_84mmM2CarlGustav),
            32 => Some(Self::_84mmM3CarlGustav),
            33 => Some(Self::_84mmM4CarlGustav),
            35 => Some(Self::_74mmPansarskottM68Miniman),
            40 => Some(Self::_84mmAlac),
            45 => Some(Self::_82mmB10Rr),
            46 => Some(Self::_107mmB11Rr),
            50 => Some(Self::_80mmBredaFolgore),
            55 => Some(Self::_120mmBatRr),
            60 => Some(Self::_73mmSpg9Kopye),
            65 => Some(Self::_88mmRcl345in),
            70 => Some(Self::_90mmPvpj110),
            75 => Some(Self::_50mmJagdfaust),
            80 => Some(Self::_30mmRheinmetallRmk30),
            85 => Some(Self::_90mmMatadorMp),
            86 => Some(Self::_90mmMatadorWb),
            87 => Some(Self::_90mmMatadorAs),
            88 => Some(Self::_60mmRgw60),
            90 => Some(Self::_88mm55S55Raikka),
            91 => Some(Self::_95mm95S5861),
            95 => Some(Self::_73mmLg40),
            96 => Some(Self::_105mmLg40),
            97 => Some(Self::_105mmLg42),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::_84mmM136At4Cs => "84mm M136 AT-4 CS",
            Self::_57mmM18Rr => "57mm M18 RR",
            Self::_75mmM20Rr => "75mm M20 RR",
            Self::_120mmM28DavyCrockett => "120mm M-28 Davy Crockett",
            Self::_155mmM29DavyCrockett => "155mm M-29 Davy Crockett",
            Self::_106mmM40RecoillessRifle => "106mm M40 Recoilless Rifle",
            Self::_82mmM60Rr => "82mm M60 RR",
            Self::_90mmM67Rr => "90mm M67 RR",
            Self::_84mmM1CarlGustav => "84mm M1 Carl Gustav",
            Self::_84mmM2CarlGustav => "84mm M2 Carl Gustav",
            Self::_84mmM3CarlGustav => "84mm M3 Carl Gustav",
            Self::_84mmM4CarlGustav => "84mm M4 Carl Gustav",
            Self::_74mmPansarskottM68Miniman => "74mm Pansarskott m/68 Miniman",
            Self::_84mmAlac => "84mm ALAC",
            Self::_82mmB10Rr => "82mm B-10 RR",
            Self::_107mmB11Rr => "107mm B-11 RR",
            Self::_80mmBredaFolgore => "80mm Breda Folgore",
            Self::_120mmBatRr => "120mm BAT RR",
            Self::_73mmSpg9Kopye => "73mm SPG-9 Kopye",
            Self::_88mmRcl345in => "88mm RCL 3.45in",
            Self::_90mmPvpj110 => "90mm Pvpj 110",
            Self::_50mmJagdfaust => "50mm Jagdfaust",
            Self::_30mmRheinmetallRmk30 => "30mm Rheinmetall RMK30",
            Self::_90mmMatadorMp => "90mm Matador-MP (RGW-90)",
            Self::_90mmMatadorWb => "90mm Matador-WB",
            Self::_90mmMatadorAs => "90mm Matador-AS",
            Self::_60mmRgw60 => "60mm RGW-60",
            Self::_88mm55S55Raikka => "88mm 55 S 55 Raikka",
            Self::_95mm95S5861 => "95mm 95 S 58-61",
            Self::_73mmLg40 => "73mm LG40",
            Self::_105mmLg40 => "105mm LG40",
            Self::_105mmLg42 => "105mm LG42",
        }
    }
}


impl Marshal for LifeFormHumanSpecificRecoillessRifles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificRecoillessRifles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificRecoillessRifles {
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
        let original = LifeFormHumanSpecificRecoillessRifles::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificRecoillessRifles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificRecoillessRifles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificRecoillessRifles::Other);
    }
}
