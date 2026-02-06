use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Capability Report [UID 358] (SISO-REF-010 uid 358)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CapabilityReport {
    #[default]
    NoCommunicationsCapability = 0,
    Reserved = 1,
    Reserved2 = 2,
    Reserved3 = 3,
    SignifiesAtLeastCommAAndCommBCapabilityAndAbilityToSetCa = 4,
    SignifiesAtLeastCommAAndCommBCapabilityAndAbilityToSetCa2 = 5,
    SignifiesAtLeastCommAAndCommBCapabilityAndAbilityToSetCa3 = 6,
    SignifiesTheDownlinkRequestDrFieldIsNotEqualTo0AndTheFlight = 7,
    NoStatement = 255,
}

impl CapabilityReport {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoCommunicationsCapability),
            1 => Some(Self::Reserved),
            2 => Some(Self::Reserved2),
            3 => Some(Self::Reserved3),
            4 => Some(Self::SignifiesAtLeastCommAAndCommBCapabilityAndAbilityToSetCa),
            5 => Some(Self::SignifiesAtLeastCommAAndCommBCapabilityAndAbilityToSetCa2),
            6 => Some(Self::SignifiesAtLeastCommAAndCommBCapabilityAndAbilityToSetCa3),
            7 => Some(Self::SignifiesTheDownlinkRequestDrFieldIsNotEqualTo0AndTheFlight),
            255 => Some(Self::NoStatement),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoCommunicationsCapability => "No Communications Capability (CA)",
            Self::Reserved => "Reserved",
            Self::Reserved2 => "Reserved",
            Self::Reserved3 => "Reserved",
            Self::SignifiesAtLeastCommAAndCommBCapabilityAndAbilityToSetCa => "Signifies at Least Comm-A and Comm-B Capability and Ability to Set CA Code 7 and on the Ground",
            Self::SignifiesAtLeastCommAAndCommBCapabilityAndAbilityToSetCa2 => "Signifies at Least Comm-A and Comm-B capability and Ability to Set CA Code 7 and Airborne",
            Self::SignifiesAtLeastCommAAndCommBCapabilityAndAbilityToSetCa3 => "Signifies at Least Comm-A and Comm-B capability and Ability to Set CA Code 7 and Either Airborne or on the Ground",
            Self::SignifiesTheDownlinkRequestDrFieldIsNotEqualTo0AndTheFlight => "Signifies the Downlink Request (DR) Field Is Not Equal To 0 and The Flight Status (FS) Field Equals 2, 3, 4 or 5, and Either Airborne or on the Ground",
            Self::NoStatement => "No Statement",
        }
    }
}


impl Marshal for CapabilityReport {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CapabilityReport {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoCommunicationsCapability))
    }
}

impl PduSize for CapabilityReport {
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
        let original = CapabilityReport::NoCommunicationsCapability;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = CapabilityReport::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[254u8]);
        let decoded = CapabilityReport::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CapabilityReport::NoCommunicationsCapability);
    }
}
