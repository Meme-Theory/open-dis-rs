use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Equipment Carry Types [UID 649] (SISO-REF-010 uid 649)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EquipmentCarryTypes {
    #[default]
    Other = 0,
    Concealed = 1,
    Holstered = 4,
    SlungOnBack = 5,
    SlungInFront = 6,
    SlungOverRightShoulder = 7,
    SlungOverLeftShoulder = 8,
    CarriedInHandLeftHanded = 16,
    CarriedInHandRightHanded = 17,
    HeldInAttackPositionLeftHanded = 24,
    HeldInAttackPositionRightHanded = 25,
    HeldUpToEar = 32,
    HeldUpToFace = 33,
    Selfie = 34,
}

impl EquipmentCarryTypes {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Concealed),
            4 => Some(Self::Holstered),
            5 => Some(Self::SlungOnBack),
            6 => Some(Self::SlungInFront),
            7 => Some(Self::SlungOverRightShoulder),
            8 => Some(Self::SlungOverLeftShoulder),
            16 => Some(Self::CarriedInHandLeftHanded),
            17 => Some(Self::CarriedInHandRightHanded),
            24 => Some(Self::HeldInAttackPositionLeftHanded),
            25 => Some(Self::HeldInAttackPositionRightHanded),
            32 => Some(Self::HeldUpToEar),
            33 => Some(Self::HeldUpToFace),
            34 => Some(Self::Selfie),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Concealed => "Concealed",
            Self::Holstered => "Holstered",
            Self::SlungOnBack => "Slung on Back",
            Self::SlungInFront => "Slung in Front",
            Self::SlungOverRightShoulder => "Slung over Right shoulder",
            Self::SlungOverLeftShoulder => "Slung over Left shoulder",
            Self::CarriedInHandLeftHanded => "Carried in Hand, left-handed",
            Self::CarriedInHandRightHanded => "Carried in Hand, right-handed",
            Self::HeldInAttackPositionLeftHanded => "Held in attack position, left-handed",
            Self::HeldInAttackPositionRightHanded => "Held in attack position, right-handed",
            Self::HeldUpToEar => "Held up to ear",
            Self::HeldUpToFace => "Held up to face",
            Self::Selfie => "Selfie",
        }
    }
}


impl Marshal for EquipmentCarryTypes {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for EquipmentCarryTypes {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for EquipmentCarryTypes {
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
        let original = EquipmentCarryTypes::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = EquipmentCarryTypes::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = EquipmentCarryTypes::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, EquipmentCarryTypes::Other);
    }
}
