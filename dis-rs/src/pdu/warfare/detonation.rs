use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::common::*;
use crate::enumerations::{DetonationResult, PduType, ProtocolFamily};
use crate::pdu::PduHeader;
use std::io::{self, Read, Write};

/// Detonation PDU (pduType=3, family=2).
/// Reports the detonation or impact of a munition.
#[derive(Debug, Clone, PartialEq)]
pub struct DetonationPdu {
    pub header: PduHeader,
    pub source_entity_id: EntityId,
    pub target_entity_id: EntityId,
    pub exploding_entity_id: EntityId,
    pub event_id: EventId,
    pub velocity: Vector3Float,
    pub location_in_world_coordinates: Vector3Double,
    pub descriptor: MunitionDescriptor,
    pub location_in_entity_coordinates: Vector3Float,
    pub detonation_result: DetonationResult,
    pub pad: u16,
    pub variable_parameters: Vec<VariableParameter>,
}

impl Default for DetonationPdu {
    fn default() -> Self {
        Self {
            header: PduHeader::new(
                PduType::Detonation,
                ProtocolFamily::Warfare,
            ),
            source_entity_id: EntityId::default(),
            target_entity_id: EntityId::default(),
            exploding_entity_id: EntityId::default(),
            event_id: EventId::default(),
            velocity: Vector3Float::default(),
            location_in_world_coordinates: Vector3Double::default(),
            descriptor: MunitionDescriptor::default(),
            location_in_entity_coordinates: Vector3Float::default(),
            detonation_result: DetonationResult::Other,
            pad: 0,
            variable_parameters: Vec::new(),
        }
    }
}

impl Marshal for DetonationPdu {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        let mut header = self.header;
        header.pdu_length = self.marshalled_size() as u16;
        header.marshal(w)?;

        self.source_entity_id.marshal(w)?;
        self.target_entity_id.marshal(w)?;
        self.exploding_entity_id.marshal(w)?;
        self.event_id.marshal(w)?;
        self.velocity.marshal(w)?;
        self.location_in_world_coordinates.marshal(w)?;
        self.descriptor.marshal(w)?;
        self.location_in_entity_coordinates.marshal(w)?;
        self.detonation_result.marshal(w)?;
        w.write_all(&[self.variable_parameters.len() as u8])?;
        w.write_all(&self.pad.to_be_bytes())?;
        for param in &self.variable_parameters {
            param.marshal(w)?;
        }
        Ok(())
    }
}

impl Unmarshal for DetonationPdu {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let header = PduHeader::unmarshal(r)?;
        Self::unmarshal_body(r, header)
    }
}

impl DetonationPdu {
    pub fn unmarshal_body(r: &mut impl Read, header: PduHeader) -> io::Result<Self> {
        let source_entity_id = EntityId::unmarshal(r)?;
        let target_entity_id = EntityId::unmarshal(r)?;
        let exploding_entity_id = EntityId::unmarshal(r)?;
        let event_id = EventId::unmarshal(r)?;
        let velocity = Vector3Float::unmarshal(r)?;
        let location_in_world_coordinates = Vector3Double::unmarshal(r)?;
        let descriptor = MunitionDescriptor::unmarshal(r)?;
        let location_in_entity_coordinates = Vector3Float::unmarshal(r)?;

        let detonation_result = DetonationResult::unmarshal(r)?;

        let mut buf1 = [0u8; 1];
        r.read_exact(&mut buf1)?;
        let num_variable_params = buf1[0];

        let mut buf2 = [0u8; 2];
        r.read_exact(&mut buf2)?;
        let pad = u16::from_be_bytes(buf2);

        let mut variable_parameters = Vec::with_capacity(num_variable_params as usize);
        for _ in 0..num_variable_params {
            variable_parameters.push(VariableParameter::unmarshal(r)?);
        }

        Ok(Self {
            header,
            source_entity_id,
            target_entity_id,
            exploding_entity_id,
            event_id,
            velocity,
            location_in_world_coordinates,
            descriptor,
            location_in_entity_coordinates,
            detonation_result,
            pad,
            variable_parameters,
        })
    }
}

impl PduSize for DetonationPdu {
    fn marshalled_size(&self) -> usize {
        12  // header
        + 6 // source_entity_id
        + 6 // target_entity_id
        + 6 // exploding_entity_id
        + 6 // event_id
        + 12 // velocity
        + 24 // location_in_world_coordinates
        + 16 // descriptor (MunitionDescriptor)
        + 12 // location_in_entity_coordinates
        + 1  // detonation_result
        + 1  // numberOfVariableParameters
        + 2  // pad
        + self.variable_parameters.iter()
            .map(|p| p.marshalled_size())
            .sum::<usize>()
        // Fixed portion: 104
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn size_no_params() {
        let pdu = DetonationPdu::default();
        assert_eq!(pdu.marshalled_size(), 104);
    }

    #[test]
    fn round_trip() {
        let mut original = DetonationPdu {
            source_entity_id: EntityId {
                simulation_address: SimulationAddress { site: 1, application: 1 },
                entity_number: 10,
            },
            target_entity_id: EntityId {
                simulation_address: SimulationAddress { site: 2, application: 1 },
                entity_number: 20,
            },
            detonation_result: DetonationResult::EntityImpact,
            ..DetonationPdu::default()
        };

        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 104);

        original.header.pdu_length = original.marshalled_size() as u16;
        let decoded = DetonationPdu::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn round_trip_with_params() {
        let mut pdu = DetonationPdu::default();
        pdu.detonation_result = DetonationResult::Detonation;
        pdu.variable_parameters.push(VariableParameter::default());

        let mut buf = Vec::new();
        pdu.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 104 + 16);

        pdu.header.pdu_length = pdu.marshalled_size() as u16;
        let decoded = DetonationPdu::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(pdu, decoded);
    }
}
