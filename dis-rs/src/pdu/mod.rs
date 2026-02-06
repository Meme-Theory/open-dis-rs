mod header;
mod raw;

pub mod entity_info;
pub mod warfare;

pub use header::PduHeader;
pub use raw::RawPdu;

use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::enumerations::PduType;
use entity_info::*;
use std::io::{self, Read, Write};
use warfare::*;

/// Top-level PDU dispatch enum. Every supported PDU type has a variant.
/// Unknown types are captured in Other(RawPdu).
#[derive(Debug, Clone, PartialEq)]
pub enum Pdu {
    EntityState(EntityStatePdu),
    Fire(FirePdu),
    Detonation(DetonationPdu),
    Collision(CollisionPdu),
    CollisionElastic(CollisionElasticPdu),
    EntityStateUpdate(EntityStateUpdatePdu),
    Other(RawPdu),
}

impl Pdu {
    /// Deserialize any PDU from a byte stream. Reads the header first,
    /// then dispatches to the correct PDU type based on pduType field.
    pub fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let header = PduHeader::unmarshal(r)?;
        match header.pdu_type {
            PduType::EntityState => Ok(Pdu::EntityState(
                EntityStatePdu::unmarshal_body(r, header)?,
            )),
            PduType::Fire => {
                Ok(Pdu::Fire(FirePdu::unmarshal_body(r, header)?))
            }
            PduType::Detonation => Ok(Pdu::Detonation(
                DetonationPdu::unmarshal_body(r, header)?,
            )),
            PduType::Collision => Ok(Pdu::Collision(
                CollisionPdu::unmarshal_body(r, header)?,
            )),
            PduType::CollisionElastic => Ok(Pdu::CollisionElastic(
                CollisionElasticPdu::unmarshal_body(r, header)?,
            )),
            PduType::EntityStateUpdate => Ok(Pdu::EntityStateUpdate(
                EntityStateUpdatePdu::unmarshal_body(r, header)?,
            )),
            _ => Ok(Pdu::Other(RawPdu::unmarshal_body(r, header)?)),
        }
    }

    pub fn header(&self) -> &PduHeader {
        match self {
            Pdu::EntityState(p) => &p.header,
            Pdu::Fire(p) => &p.header,
            Pdu::Detonation(p) => &p.header,
            Pdu::Collision(p) => &p.header,
            Pdu::CollisionElastic(p) => &p.header,
            Pdu::EntityStateUpdate(p) => &p.header,
            Pdu::Other(p) => &p.header,
        }
    }
}

impl Marshal for Pdu {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        match self {
            Pdu::EntityState(p) => p.marshal(w),
            Pdu::Fire(p) => p.marshal(w),
            Pdu::Detonation(p) => p.marshal(w),
            Pdu::Collision(p) => p.marshal(w),
            Pdu::CollisionElastic(p) => p.marshal(w),
            Pdu::EntityStateUpdate(p) => p.marshal(w),
            Pdu::Other(p) => p.marshal(w),
        }
    }
}

impl PduSize for Pdu {
    fn marshalled_size(&self) -> usize {
        match self {
            Pdu::EntityState(p) => p.marshalled_size(),
            Pdu::Fire(p) => p.marshalled_size(),
            Pdu::Detonation(p) => p.marshalled_size(),
            Pdu::Collision(p) => p.marshalled_size(),
            Pdu::CollisionElastic(p) => p.marshalled_size(),
            Pdu::EntityStateUpdate(p) => p.marshalled_size(),
            Pdu::Other(p) => p.marshalled_size(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::*;
    use crate::enumerations::{ProtocolFamily, ProtocolVersion};
    use std::io::Cursor;

    #[test]
    fn dispatch_entity_state() {
        let pdu = EntityStatePdu {
            entity_id: EntityId {
                simulation_address: SimulationAddress { site: 1, application: 2 },
                entity_number: 3,
            },
            ..EntityStatePdu::default()
        };

        let mut buf = Vec::new();
        pdu.marshal(&mut buf).unwrap();

        let decoded = Pdu::unmarshal(&mut Cursor::new(&buf)).unwrap();
        match decoded {
            Pdu::EntityState(ref es) => {
                assert_eq!(es.entity_id.entity_number, 3);
            }
            _ => panic!("Expected EntityState variant"),
        }
        assert_eq!(decoded.header().pdu_type, PduType::EntityState);
    }

    #[test]
    fn dispatch_fire() {
        let pdu = FirePdu::default();
        let mut buf = Vec::new();
        pdu.marshal(&mut buf).unwrap();

        let decoded = Pdu::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert!(matches!(decoded, Pdu::Fire(_)));
    }

    #[test]
    fn dispatch_detonation() {
        let pdu = DetonationPdu::default();
        let mut buf = Vec::new();
        pdu.marshal(&mut buf).unwrap();

        let decoded = Pdu::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert!(matches!(decoded, Pdu::Detonation(_)));
    }

    #[test]
    fn dispatch_unknown_to_other() {
        // Create a raw PDU with unknown type (wire byte 200 -> PduType::Other)
        let raw = RawPdu {
            header: PduHeader {
                protocol_version: ProtocolVersion::Ieee1278_1_2012,
                exercise_id: 0,
                pdu_type: PduType::Other,
                protocol_family: ProtocolFamily::Other,
                timestamp: 0,
                pdu_length: 20,
                pdu_status: 0,
                padding: 0,
            },
            body: vec![0; 8],
        };
        let mut buf = Vec::new();
        raw.marshal(&mut buf).unwrap();

        let decoded = Pdu::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert!(matches!(decoded, Pdu::Other(_)));
    }

    #[test]
    fn pdu_enum_round_trip() {
        let mut fire = FirePdu {
            range: 5000.0,
            ..FirePdu::default()
        };

        let original = Pdu::Fire(fire.clone());
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());

        // Marshal writes the correct pdu_length; sync for comparison
        fire.header.pdu_length = fire.marshalled_size() as u16;
        let expected = Pdu::Fire(fire);
        let decoded = Pdu::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(expected, decoded);
    }
}
