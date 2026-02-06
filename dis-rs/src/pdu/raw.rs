use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::pdu::PduHeader;
use std::io::{self, Read, Write};

/// Holds the raw body bytes for PDU types we do not recognize.
/// Preserves the original data for forwarding or later analysis.
#[derive(Debug, Clone, PartialEq)]
pub struct RawPdu {
    pub header: PduHeader,
    pub body: Vec<u8>,
}

impl RawPdu {
    pub fn unmarshal_body(r: &mut impl Read, header: PduHeader) -> io::Result<Self> {
        // Read remaining bytes based on header length
        let body_len = (header.pdu_length as usize).saturating_sub(header.marshalled_size());
        let mut body = vec![0u8; body_len];
        if body_len > 0 {
            r.read_exact(&mut body)?;
        }
        Ok(Self { header, body })
    }
}

impl Marshal for RawPdu {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        self.header.marshal(w)?;
        w.write_all(&self.body)?;
        Ok(())
    }
}

impl Unmarshal for RawPdu {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let header = PduHeader::unmarshal(r)?;
        Self::unmarshal_body(r, header)
    }
}

impl PduSize for RawPdu {
    fn marshalled_size(&self) -> usize {
        self.header.marshalled_size() + self.body.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enumerations::PduType;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = RawPdu {
            header: PduHeader {
                pdu_type: PduType::Other,
                pdu_length: 20,
                ..PduHeader::default()
            },
            body: vec![1, 2, 3, 4, 5, 6, 7, 8],
        };

        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 20);

        let decoded = RawPdu::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }
}
