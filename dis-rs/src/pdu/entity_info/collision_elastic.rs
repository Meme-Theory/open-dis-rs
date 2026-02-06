use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::common::*;
use crate::enumerations::{PduType, ProtocolFamily};
use crate::pdu::PduHeader;
use std::io::{self, Read, Write};

/// Collision Elastic PDU (pduType=66, family=1).
/// Reports an elastic collision between two entities, including
/// intermediate collision results for physics simulation.
#[derive(Debug, Clone, PartialEq)]
pub struct CollisionElasticPdu {
    pub header: PduHeader,
    pub issuing_entity_id: EntityId,
    pub colliding_entity_id: EntityId,
    pub collision_event_id: EventId,
    pub pad: u16,
    pub contact_velocity: Vector3Float,
    pub mass: f32,
    pub location_of_impact: Vector3Float,
    pub collision_intermediate_result_xx: f32,
    pub collision_intermediate_result_xy: f32,
    pub collision_intermediate_result_xz: f32,
    pub collision_intermediate_result_yy: f32,
    pub collision_intermediate_result_yz: f32,
    pub collision_intermediate_result_zz: f32,
    pub unit_surface_normal: Vector3Float,
    pub coefficient_of_restitution: f32,
}

impl Default for CollisionElasticPdu {
    fn default() -> Self {
        Self {
            header: PduHeader::new(
                PduType::CollisionElastic,
                ProtocolFamily::EntityInformationInteraction,
            ),
            issuing_entity_id: EntityId::default(),
            colliding_entity_id: EntityId::default(),
            collision_event_id: EventId::default(),
            pad: 0,
            contact_velocity: Vector3Float::default(),
            mass: 0.0,
            location_of_impact: Vector3Float::default(),
            collision_intermediate_result_xx: 0.0,
            collision_intermediate_result_xy: 0.0,
            collision_intermediate_result_xz: 0.0,
            collision_intermediate_result_yy: 0.0,
            collision_intermediate_result_yz: 0.0,
            collision_intermediate_result_zz: 0.0,
            unit_surface_normal: Vector3Float::default(),
            coefficient_of_restitution: 0.0,
        }
    }
}

impl Marshal for CollisionElasticPdu {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        let mut header = self.header;
        header.pdu_length = self.marshalled_size() as u16;
        header.marshal(w)?;

        self.issuing_entity_id.marshal(w)?;
        self.colliding_entity_id.marshal(w)?;
        self.collision_event_id.marshal(w)?;
        w.write_all(&self.pad.to_be_bytes())?;
        self.contact_velocity.marshal(w)?;
        w.write_all(&self.mass.to_be_bytes())?;
        self.location_of_impact.marshal(w)?;
        w.write_all(&self.collision_intermediate_result_xx.to_be_bytes())?;
        w.write_all(&self.collision_intermediate_result_xy.to_be_bytes())?;
        w.write_all(&self.collision_intermediate_result_xz.to_be_bytes())?;
        w.write_all(&self.collision_intermediate_result_yy.to_be_bytes())?;
        w.write_all(&self.collision_intermediate_result_yz.to_be_bytes())?;
        w.write_all(&self.collision_intermediate_result_zz.to_be_bytes())?;
        self.unit_surface_normal.marshal(w)?;
        w.write_all(&self.coefficient_of_restitution.to_be_bytes())?;
        Ok(())
    }
}

impl Unmarshal for CollisionElasticPdu {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let header = PduHeader::unmarshal(r)?;
        Self::unmarshal_body(r, header)
    }
}

impl CollisionElasticPdu {
    pub fn unmarshal_body(r: &mut impl Read, header: PduHeader) -> io::Result<Self> {
        let issuing_entity_id = EntityId::unmarshal(r)?;
        let colliding_entity_id = EntityId::unmarshal(r)?;
        let collision_event_id = EventId::unmarshal(r)?;

        let mut buf2 = [0u8; 2];
        r.read_exact(&mut buf2)?;
        let pad = u16::from_be_bytes(buf2);

        let contact_velocity = Vector3Float::unmarshal(r)?;

        let mut buf4 = [0u8; 4];
        r.read_exact(&mut buf4)?;
        let mass = f32::from_be_bytes(buf4);

        let location_of_impact = Vector3Float::unmarshal(r)?;

        r.read_exact(&mut buf4)?;
        let collision_intermediate_result_xx = f32::from_be_bytes(buf4);
        r.read_exact(&mut buf4)?;
        let collision_intermediate_result_xy = f32::from_be_bytes(buf4);
        r.read_exact(&mut buf4)?;
        let collision_intermediate_result_xz = f32::from_be_bytes(buf4);
        r.read_exact(&mut buf4)?;
        let collision_intermediate_result_yy = f32::from_be_bytes(buf4);
        r.read_exact(&mut buf4)?;
        let collision_intermediate_result_yz = f32::from_be_bytes(buf4);
        r.read_exact(&mut buf4)?;
        let collision_intermediate_result_zz = f32::from_be_bytes(buf4);

        let unit_surface_normal = Vector3Float::unmarshal(r)?;

        r.read_exact(&mut buf4)?;
        let coefficient_of_restitution = f32::from_be_bytes(buf4);

        Ok(Self {
            header,
            issuing_entity_id,
            colliding_entity_id,
            collision_event_id,
            pad,
            contact_velocity,
            mass,
            location_of_impact,
            collision_intermediate_result_xx,
            collision_intermediate_result_xy,
            collision_intermediate_result_xz,
            collision_intermediate_result_yy,
            collision_intermediate_result_yz,
            collision_intermediate_result_zz,
            unit_surface_normal,
            coefficient_of_restitution,
        })
    }
}

impl PduSize for CollisionElasticPdu {
    fn marshalled_size(&self) -> usize {
        12  // header
        + 6 // issuing_entity_id
        + 6 // colliding_entity_id
        + 6 // collision_event_id
        + 2 // pad
        + 12 // contact_velocity
        + 4  // mass
        + 12 // location_of_impact
        + 4  // xx
        + 4  // xy
        + 4  // xz
        + 4  // yy
        + 4  // yz
        + 4  // zz
        + 12 // unit_surface_normal
        + 4  // coefficient_of_restitution
        // Total: 100
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn size() {
        let pdu = CollisionElasticPdu::default();
        assert_eq!(pdu.marshalled_size(), 100);
    }

    #[test]
    fn round_trip() {
        let mut original = CollisionElasticPdu {
            mass: 50000.0,
            coefficient_of_restitution: 0.85,
            ..CollisionElasticPdu::default()
        };

        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 100);

        original.header.pdu_length = original.marshalled_size() as u16;
        let decoded = CollisionElasticPdu::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }
}
