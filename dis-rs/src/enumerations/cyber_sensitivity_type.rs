use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Sensitivity Type [UID 696] (SISO-REF-010 uid 696)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberSensitivityType {
    #[default]
    Unclassified = 1,
    Confidential = 2,
    Fouo = 3,
    Secret = 4,
    SecretNoForn = 5,
    Ts = 6,
    TsSci = 7,
    NatoRestricted = 8,
    NatoConfidential = 9,
    NatoSecret = 10,
    CosmicTopSecret = 11,
    FveyProprietary = 12,
    Proprietary = 13,
    Pii = 14,
    Hipaa = 15,
    Gdpr = 16,
    Public = 17,
    Cui = 18,
}

impl CyberSensitivityType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Unclassified),
            2 => Some(Self::Confidential),
            3 => Some(Self::Fouo),
            4 => Some(Self::Secret),
            5 => Some(Self::SecretNoForn),
            6 => Some(Self::Ts),
            7 => Some(Self::TsSci),
            8 => Some(Self::NatoRestricted),
            9 => Some(Self::NatoConfidential),
            10 => Some(Self::NatoSecret),
            11 => Some(Self::CosmicTopSecret),
            12 => Some(Self::FveyProprietary),
            13 => Some(Self::Proprietary),
            14 => Some(Self::Pii),
            15 => Some(Self::Hipaa),
            16 => Some(Self::Gdpr),
            17 => Some(Self::Public),
            18 => Some(Self::Cui),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Unclassified => "Unclassified",
            Self::Confidential => "Confidential",
            Self::Fouo => "FOUO",
            Self::Secret => "Secret",
            Self::SecretNoForn => "Secret NoForn",
            Self::Ts => "TS",
            Self::TsSci => "TS_SCI",
            Self::NatoRestricted => "NATO Restricted",
            Self::NatoConfidential => "NATO Confidential",
            Self::NatoSecret => "NATO Secret",
            Self::CosmicTopSecret => "Cosmic Top Secret",
            Self::FveyProprietary => "FVEY Proprietary",
            Self::Proprietary => "Proprietary",
            Self::Pii => "PII",
            Self::Hipaa => "HIPAA",
            Self::Gdpr => "GDPR",
            Self::Public => "Public",
            Self::Cui => "CUI",
        }
    }
}


impl Marshal for CyberSensitivityType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberSensitivityType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Unclassified))
    }
}

impl PduSize for CyberSensitivityType {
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
        let original = CyberSensitivityType::Unclassified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberSensitivityType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberSensitivityType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberSensitivityType::Unclassified);
    }
}
