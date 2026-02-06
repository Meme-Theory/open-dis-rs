use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::enumerations::{PduType, ProtocolFamily, ProtocolVersion};
use std::io::{self, Read, Write};

/// DIS PDU header. Present at the start of every PDU.
///
/// Wire layout (12 bytes):
///   protocolVersion(u8), exerciseId(u8), pduType(u8), protocolFamily(u8),
///   timestamp(u32), pduLength(u16), pduStatus(u8), padding(u8)
///
/// In DIS 5/6, bytes 10-11 are both padding (pduStatus not present).
/// In DIS 7, byte 10 is pduStatus and byte 11 is padding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PduHeader {
    pub protocol_version: ProtocolVersion,
    pub exercise_id: u8,
    pub pdu_type: PduType,
    pub protocol_family: ProtocolFamily,
    pub timestamp: u32,
    pub pdu_length: u16,
    pub pdu_status: u8,
    pub padding: u8,
}

impl Default for PduHeader {
    fn default() -> Self {
        Self {
            protocol_version: ProtocolVersion::Ieee1278_1_2012,
            exercise_id: 0,
            pdu_type: PduType::Other,
            protocol_family: ProtocolFamily::Other,
            timestamp: 0,
            pdu_length: 0,
            pdu_status: 0,
            padding: 0,
        }
    }
}

impl PduHeader {
    pub fn new(pdu_type: PduType, protocol_family: ProtocolFamily) -> Self {
        Self {
            pdu_type,
            protocol_family,
            ..Self::default()
        }
    }
}

impl Marshal for PduHeader {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        self.protocol_version.marshal(w)?;
        w.write_all(&[self.exercise_id])?;
        self.pdu_type.marshal(w)?;
        self.protocol_family.marshal(w)?;
        w.write_all(&self.timestamp.to_be_bytes())?;
        w.write_all(&self.pdu_length.to_be_bytes())?;
        w.write_all(&[self.pdu_status])?;
        w.write_all(&[self.padding])?;
        Ok(())
    }
}

impl Unmarshal for PduHeader {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let protocol_version = ProtocolVersion::unmarshal(r)?;
        let mut buf1 = [0u8; 1];
        r.read_exact(&mut buf1)?;
        let exercise_id = buf1[0];
        let pdu_type = PduType::unmarshal(r)?;
        let protocol_family = ProtocolFamily::unmarshal(r)?;
        let mut buf4 = [0u8; 4];
        r.read_exact(&mut buf4)?;
        let timestamp = u32::from_be_bytes(buf4);
        let mut buf2 = [0u8; 2];
        r.read_exact(&mut buf2)?;
        let pdu_length = u16::from_be_bytes(buf2);
        r.read_exact(&mut buf1)?;
        let pdu_status = buf1[0];
        r.read_exact(&mut buf1)?;
        let padding = buf1[0];

        Ok(Self {
            protocol_version,
            exercise_id,
            pdu_type,
            protocol_family,
            timestamp,
            pdu_length,
            pdu_status,
            padding,
        })
    }
}

impl PduSize for PduHeader {
    fn marshalled_size(&self) -> usize {
        12
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = PduHeader {
            protocol_version: ProtocolVersion::Ieee1278_1_2012,
            exercise_id: 1,
            pdu_type: PduType::EntityState,
            protocol_family: ProtocolFamily::EntityInformationInteraction,
            timestamp: 0x12345678,
            pdu_length: 144,
            pdu_status: 0,
            padding: 0,
        };
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());
        assert_eq!(buf.len(), 12);
        let decoded = PduHeader::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn wire_format() {
        let header = PduHeader {
            protocol_version: ProtocolVersion::Ieee1278_1_2012,
            exercise_id: 1,
            pdu_type: PduType::EntityState,
            protocol_family: ProtocolFamily::EntityInformationInteraction,
            timestamp: 0,
            pdu_length: 144,
            pdu_status: 0,
            padding: 0,
        };
        let mut buf = Vec::new();
        header.marshal(&mut buf).unwrap();
        assert_eq!(buf[0], 7);   // protocol version
        assert_eq!(buf[1], 1);   // exercise ID
        assert_eq!(buf[2], 1);   // pdu type
        assert_eq!(buf[3], 1);   // protocol family
        assert_eq!(buf[8], 0);   // pdu length high byte
        assert_eq!(buf[9], 144); // pdu length low byte
    }
}
