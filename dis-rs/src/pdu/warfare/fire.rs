use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::common::*;
use crate::enumerations::{PduType, ProtocolFamily};
use crate::pdu::PduHeader;
use std::io::{self, Read, Write};

/// Fire PDU (pduType=2, family=2).
/// Reports the firing of a munition or expendable.
#[derive(Debug, Clone, PartialEq)]
pub struct FirePdu {
    pub header: PduHeader,
    pub firing_entity_id: EntityId,
    pub target_entity_id: EntityId,
    pub munition_expendable_id: EntityId,
    pub event_id: EventId,
    pub fire_mission_index: u32,
    pub location_in_world_coordinates: Vector3Double,
    pub descriptor: MunitionDescriptor,
    pub velocity: Vector3Float,
    pub range: f32,
}

impl Default for FirePdu {
    fn default() -> Self {
        Self {
            header: PduHeader::new(
                PduType::Fire,
                ProtocolFamily::Warfare,
            ),
            firing_entity_id: EntityId::default(),
            target_entity_id: EntityId::default(),
            munition_expendable_id: EntityId::default(),
            event_id: EventId::default(),
            fire_mission_index: 0,
            location_in_world_coordinates: Vector3Double::default(),
            descriptor: MunitionDescriptor::default(),
            velocity: Vector3Float::default(),
            range: 0.0,
        }
    }
}

impl Marshal for FirePdu {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        let mut header = self.header;
        header.pdu_length = self.marshalled_size() as u16;
        header.marshal(w)?;

        self.firing_entity_id.marshal(w)?;
        self.target_entity_id.marshal(w)?;
        self.munition_expendable_id.marshal(w)?;
        self.event_id.marshal(w)?;
        w.write_all(&self.fire_mission_index.to_be_bytes())?;
        self.location_in_world_coordinates.marshal(w)?;
        self.descriptor.marshal(w)?;
        self.velocity.marshal(w)?;
        w.write_all(&self.range.to_be_bytes())?;
        Ok(())
    }
}

impl Unmarshal for FirePdu {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let header = PduHeader::unmarshal(r)?;
        Self::unmarshal_body(r, header)
    }
}

impl FirePdu {
    pub fn unmarshal_body(r: &mut impl Read, header: PduHeader) -> io::Result<Self> {
        let firing_entity_id = EntityId::unmarshal(r)?;
        let target_entity_id = EntityId::unmarshal(r)?;
        let munition_expendable_id = EntityId::unmarshal(r)?;
        let event_id = EventId::unmarshal(r)?;

        let mut buf4 = [0u8; 4];
        r.read_exact(&mut buf4)?;
        let fire_mission_index = u32::from_be_bytes(buf4);

        let location_in_world_coordinates = Vector3Double::unmarshal(r)?;
        let descriptor = MunitionDescriptor::unmarshal(r)?;
        let velocity = Vector3Float::unmarshal(r)?;

        r.read_exact(&mut buf4)?;
        let range = f32::from_be_bytes(buf4);

        Ok(Self {
            header,
            firing_entity_id,
            target_entity_id,
            munition_expendable_id,
            event_id,
            fire_mission_index,
            location_in_world_coordinates,
            descriptor,
            velocity,
            range,
        })
    }
}

impl PduSize for FirePdu {
    fn marshalled_size(&self) -> usize {
        12  // header
        + 6 // firing_entity_id
        + 6 // target_entity_id
        + 6 // munition_expendable_id
        + 6 // event_id
        + 4 // fire_mission_index
        + 24 // location_in_world_coordinates
        + 16 // descriptor (MunitionDescriptor)
        + 12 // velocity
        + 4  // range
        // Total: 96
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enumerations::{Country, EntityKind, FuseType, PlatformDomain, WarheadType};
    use std::io::Cursor;

    #[test]
    fn size() {
        let pdu = FirePdu::default();
        assert_eq!(pdu.marshalled_size(), 96);
    }

    #[test]
    fn round_trip() {
        let mut original = FirePdu {
            firing_entity_id: EntityId {
                simulation_address: SimulationAddress { site: 1, application: 1 },
                entity_number: 10,
            },
            target_entity_id: EntityId {
                simulation_address: SimulationAddress { site: 2, application: 1 },
                entity_number: 20,
            },
            descriptor: MunitionDescriptor {
                munition_type: EntityType {
                    entity_kind: EntityKind::Munition,
                    domain: PlatformDomain::Other,
                    country: Country::UnitedStatesOfAmerica,
                    category: 2,
                    subcategory: 2,
                    specific: 0,
                    extra: 0,
                },
                warhead: WarheadType::HighExplosive,
                fuse: FuseType::ContactInstant,
                quantity: 1,
                rate: 0,
            },
            range: 3000.0,
            ..FirePdu::default()
        };

        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 96);

        original.header.pdu_length = original.marshalled_size() as u16;
        let decoded = FirePdu::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }
}
