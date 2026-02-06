use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-High Power Rifles [UID 475] (SISO-REF-010 uid 475)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificHighPowerRifles {
    #[default]
    Other = 0,
    _762mmM14 = 10,
    _762mmRemington700 = 11,
    _762mmSigSauerSsg2000 = 12,
    _762mmStonerSr25 = 13,
    _762mmMosinNagantModel189130 = 14,
    _762mmHk417 = 15,
    _762mmHk41716Recce = 16,
    _765mmBarM1918 = 50,
    _765mmM1Garand = 51,
}

impl LifeFormHumanSpecificHighPowerRifles {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            10 => Some(Self::_762mmM14),
            11 => Some(Self::_762mmRemington700),
            12 => Some(Self::_762mmSigSauerSsg2000),
            13 => Some(Self::_762mmStonerSr25),
            14 => Some(Self::_762mmMosinNagantModel189130),
            15 => Some(Self::_762mmHk417),
            16 => Some(Self::_762mmHk41716Recce),
            50 => Some(Self::_765mmBarM1918),
            51 => Some(Self::_765mmM1Garand),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::_762mmM14 => "7.62mm M14",
            Self::_762mmRemington700 => "7.62mm Remington 700",
            Self::_762mmSigSauerSsg2000 => "7.62mm SIG-Sauer SSG-2000",
            Self::_762mmStonerSr25 => "7.62mm Stoner SR-25",
            Self::_762mmMosinNagantModel189130 => "7.62mm Mosin-Nagant Model 1891/30",
            Self::_762mmHk417 => "7.62mm HK417",
            Self::_762mmHk41716Recce => "7.62mm HK417 16\" Recce",
            Self::_765mmBarM1918 => "7.65mm BAR M1918",
            Self::_765mmM1Garand => "7.65mm M1 Garand",
        }
    }
}


impl Marshal for LifeFormHumanSpecificHighPowerRifles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificHighPowerRifles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificHighPowerRifles {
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
        let original = LifeFormHumanSpecificHighPowerRifles::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificHighPowerRifles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificHighPowerRifles::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificHighPowerRifles::Other);
    }
}
