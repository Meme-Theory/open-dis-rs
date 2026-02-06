use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// CIGI Extension Packet ID [UID 780] (SISO-REF-010 uid 780)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CigiExtensionPacketId(pub u16);

#[allow(non_upper_case_globals)]
impl CigiExtensionPacketId {
    pub const ImageCaptureRequestPacketId: Self = Self(4096);
    pub const ImageCaptureResponsePacketId: Self = Self(4097);
    pub const StateNotificationRequestPacketId: Self = Self(4098);
    pub const StateNotificationResponsePacketId: Self = Self(4099);
    pub const GlobalRefFrameDefPacketId: Self = Self(5000);

    pub fn description(self) -> &'static str {
        match self.0 {
            4096 => "Image Capture Request packet ID",
            4097 => "Image Capture Response packet ID",
            4098 => "State Notification Request Packet ID",
            4099 => "State Notification Response Packet ID",
            5000 => "GlobalRefFrameDef Packet ID",
            _ => "Unknown",
        }
    }
}

impl Marshal for CigiExtensionPacketId {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.0.to_be_bytes())
    }
}

impl Unmarshal for CigiExtensionPacketId {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 2];
        r.read_exact(&mut buf)?;
        Ok(Self(u16::from_be_bytes(buf)))
    }
}

impl PduSize for CigiExtensionPacketId {
    fn marshalled_size(&self) -> usize {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = CigiExtensionPacketId::ImageCaptureRequestPacketId;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 2);
        let decoded = CigiExtensionPacketId::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_value_preserved() {
        let original = CigiExtensionPacketId(9999);
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        let decoded = CigiExtensionPacketId::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
        assert_eq!(decoded.description(), "Unknown");
    }
}
