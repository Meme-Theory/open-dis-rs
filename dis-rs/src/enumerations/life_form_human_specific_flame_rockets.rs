use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Flame Rockets [UID 522] (SISO-REF-010 uid 522)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificFlameRockets {
    #[default]
    Other = 0,
    _66mmM202Flash = 20,
    _62mmFhj84 = 30,
    _90mmC90CrFim = 40,
    _93mmRpoAShmel = 50,
    _93mmRpoZShmel = 51,
    _93mmRpoDShmel = 52,
}

impl LifeFormHumanSpecificFlameRockets {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            20 => Some(Self::_66mmM202Flash),
            30 => Some(Self::_62mmFhj84),
            40 => Some(Self::_90mmC90CrFim),
            50 => Some(Self::_93mmRpoAShmel),
            51 => Some(Self::_93mmRpoZShmel),
            52 => Some(Self::_93mmRpoDShmel),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::_66mmM202Flash => "66mm M202 Flash",
            Self::_62mmFhj84 => "62mm FHJ-84",
            Self::_90mmC90CrFim => "90mm C90-CR-FIM (M3)",
            Self::_93mmRpoAShmel => "93mm RPO-A Shmel",
            Self::_93mmRpoZShmel => "93mm RPO-Z Shmel",
            Self::_93mmRpoDShmel => "93mm RPO-D Shmel",
        }
    }
}


impl Marshal for LifeFormHumanSpecificFlameRockets {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificFlameRockets {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificFlameRockets {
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
        let original = LifeFormHumanSpecificFlameRockets::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificFlameRockets::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificFlameRockets::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificFlameRockets::Other);
    }
}
