use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Intercom Control-Control Type [UID 180] (SISO-REF-010 uid 180)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IntercomControlControlType {
    #[default]
    Reserved = 0,
    Status = 1,
    RequestAcknowledgeRequired = 2,
    RequestNoAcknowledge = 3,
    AckRequestGranted = 4,
    NackRequestDenied = 5,
}

impl IntercomControlControlType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Reserved),
            1 => Some(Self::Status),
            2 => Some(Self::RequestAcknowledgeRequired),
            3 => Some(Self::RequestNoAcknowledge),
            4 => Some(Self::AckRequestGranted),
            5 => Some(Self::NackRequestDenied),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Reserved => "Reserved",
            Self::Status => "Status",
            Self::RequestAcknowledgeRequired => "Request - Acknowledge Required",
            Self::RequestNoAcknowledge => "Request - No Acknowledge",
            Self::AckRequestGranted => "Ack - Request Granted",
            Self::NackRequestDenied => "Nack - Request Denied",
        }
    }
}


impl Marshal for IntercomControlControlType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IntercomControlControlType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Reserved))
    }
}

impl PduSize for IntercomControlControlType {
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
        let original = IntercomControlControlType::Reserved;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IntercomControlControlType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IntercomControlControlType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IntercomControlControlType::Reserved);
    }
}
