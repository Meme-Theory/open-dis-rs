use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Sub Machine Gun [UID 482] (SISO-REF-010 uid 482)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificSubMachineGun {
    #[default]
    Other = 0,
    _545mmAks74u = 10,
    _556mmDaewooK1a = 20,
    _765mmSaVz61Skorpion = 40,
    _9mmDaewooK7 = 60,
    _9mmMac10 = 61,
    _9mmMadsenMkIi = 62,
    _9mmMiniUzi = 63,
    _9mmModel83SkorpionSmg = 64,
    _9mmMp5a2 = 65,
    _9mmMp5N = 66,
    _9mmSterlingSmg = 67,
    _9mmTypeCf05 = 68,
    _9mmUzi = 69,
    _9mmCzScorpionEvo = 70,
    _9mmMp7a2 = 71,
    _9mmUmp9 = 72,
}

impl LifeFormHumanSpecificSubMachineGun {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            10 => Some(Self::_545mmAks74u),
            20 => Some(Self::_556mmDaewooK1a),
            40 => Some(Self::_765mmSaVz61Skorpion),
            60 => Some(Self::_9mmDaewooK7),
            61 => Some(Self::_9mmMac10),
            62 => Some(Self::_9mmMadsenMkIi),
            63 => Some(Self::_9mmMiniUzi),
            64 => Some(Self::_9mmModel83SkorpionSmg),
            65 => Some(Self::_9mmMp5a2),
            66 => Some(Self::_9mmMp5N),
            67 => Some(Self::_9mmSterlingSmg),
            68 => Some(Self::_9mmTypeCf05),
            69 => Some(Self::_9mmUzi),
            70 => Some(Self::_9mmCzScorpionEvo),
            71 => Some(Self::_9mmMp7a2),
            72 => Some(Self::_9mmUmp9),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::_545mmAks74u => "5.45mm AKS-74U (AKSU-74)",
            Self::_556mmDaewooK1a => "5.56mm Daewoo K1A",
            Self::_765mmSaVz61Skorpion => "7.65mm Sa vz 61 Skorpion",
            Self::_9mmDaewooK7 => "9mm Daewoo K7",
            Self::_9mmMac10 => "9mm MAC-10",
            Self::_9mmMadsenMkIi => "9mm Madsen MK II",
            Self::_9mmMiniUzi => "9mm Mini-Uzi",
            Self::_9mmModel83SkorpionSmg => "9mm Model 83 Skorpion SMG",
            Self::_9mmMp5a2 => "9mm MP5A2",
            Self::_9mmMp5N => "9mm MP5-N",
            Self::_9mmSterlingSmg => "9mm Sterling SMG",
            Self::_9mmTypeCf05 => "9mm Type CF-05",
            Self::_9mmUzi => "9mm Uzi",
            Self::_9mmCzScorpionEvo => "9mm CZ Scorpion Evo",
            Self::_9mmMp7a2 => "9mm MP7A2",
            Self::_9mmUmp9 => "9mm UMP9",
        }
    }
}


impl Marshal for LifeFormHumanSpecificSubMachineGun {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificSubMachineGun {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificSubMachineGun {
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
        let original = LifeFormHumanSpecificSubMachineGun::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificSubMachineGun::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificSubMachineGun::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificSubMachineGun::Other);
    }
}
