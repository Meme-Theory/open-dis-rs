use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::common::*;
use crate::enumerations::{CollisionType, PduType, ProtocolFamily};
use crate::pdu::PduHeader;
use std::io::{self, Read, Write};

/// Collision PDU (pduType=4, family=1).
/// Reports a collision between two entities.
#[derive(Debug, Clone, PartialEq)]
pub struct CollisionPdu {
    pub header: PduHeader,
    pub issuing_entity_id: EntityId,
    pub colliding_entity_id: EntityId,
    pub event_id: EventId,
    pub collision_type: CollisionType,
    pub pad: u8,
    pub velocity: Vector3Float,
    pub mass: f32,
    pub location: Vector3Float,
}

impl Default for CollisionPdu {
    fn default() -> Self {
        Self {
            header: PduHeader::new(
                PduType::Collision,
                ProtocolFamily::EntityInformationInteraction,
            ),
            issuing_entity_id: EntityId::default(),
            colliding_entity_id: EntityId::default(),
            event_id: EventId::default(),
            collision_type: CollisionType::Inelastic,
            pad: 0,
            velocity: Vector3Float::default(),
            mass: 0.0,
            location: Vector3Float::default(),
        }
    }
}

impl Marshal for CollisionPdu {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        let mut header = self.header;
        header.pdu_length = self.marshalled_size() as u16;
        header.marshal(w)?;

        self.issuing_entity_id.marshal(w)?;
        self.colliding_entity_id.marshal(w)?;
        self.event_id.marshal(w)?;
        self.collision_type.marshal(w)?;
        w.write_all(&[self.pad])?;
        self.velocity.marshal(w)?;
        w.write_all(&self.mass.to_be_bytes())?;
        self.location.marshal(w)?;
        Ok(())
    }
}

impl Unmarshal for CollisionPdu {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let header = PduHeader::unmarshal(r)?;
        Self::unmarshal_body(r, header)
    }
}

impl CollisionPdu {
    pub fn unmarshal_body(r: &mut impl Read, header: PduHeader) -> io::Result<Self> {
        let issuing_entity_id = EntityId::unmarshal(r)?;
        let colliding_entity_id = EntityId::unmarshal(r)?;
        let event_id = EventId::unmarshal(r)?;
        let collision_type = CollisionType::unmarshal(r)?;

        let mut buf1 = [0u8; 1];
        r.read_exact(&mut buf1)?;
        let pad = buf1[0];

        let velocity = Vector3Float::unmarshal(r)?;

        let mut buf4 = [0u8; 4];
        r.read_exact(&mut buf4)?;
        let mass = f32::from_be_bytes(buf4);

        let location = Vector3Float::unmarshal(r)?;

        Ok(Self {
            header,
            issuing_entity_id,
            colliding_entity_id,
            event_id,
            collision_type,
            pad,
            velocity,
            mass,
            location,
        })
    }
}

impl PduSize for CollisionPdu {
    fn marshalled_size(&self) -> usize {
        12 // header
        + 6 // issuing_entity_id
        + 6 // colliding_entity_id
        + 6 // event_id
        + 1 // collision_type
        + 1 // pad
        + 12 // velocity
        + 4 // mass
        + 12 // location
        // Total: 60
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn size() {
        let pdu = CollisionPdu::default();
        assert_eq!(pdu.marshalled_size(), 60);
    }

    #[test]
    fn round_trip() {
        let mut original = CollisionPdu {
            issuing_entity_id: EntityId {
                simulation_address: SimulationAddress { site: 1, application: 1 },
                entity_number: 10,
            },
            colliding_entity_id: EntityId {
                simulation_address: SimulationAddress { site: 1, application: 1 },
                entity_number: 20,
            },
            collision_type: CollisionType::Elastic,
            mass: 50000.0,
            ..CollisionPdu::default()
        };

        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());

        // Marshal writes the correct pdu_length; sync original for comparison
        original.header.pdu_length = original.marshalled_size() as u16;
        let decoded = CollisionPdu::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }
}
