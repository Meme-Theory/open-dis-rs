use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::common::*;
use crate::enumerations::{ForceId, PduType, ProtocolFamily};
use crate::pdu::PduHeader;
use std::io::{self, Read, Write};

/// Entity State PDU (pduType=1, family=1).
/// Reports the state of an entity in the simulation world.
/// This is the most common PDU in any DIS exercise.
#[derive(Debug, Clone, PartialEq)]
pub struct EntityStatePdu {
    pub header: PduHeader,
    pub entity_id: EntityId,
    pub force_id: ForceId,
    pub entity_type: EntityType,
    pub alternative_entity_type: EntityType,
    pub entity_linear_velocity: Vector3Float,
    pub entity_location: Vector3Double,
    pub entity_orientation: EulerAngles,
    pub entity_appearance: u32,
    pub dead_reckoning_parameters: DeadReckoningParameters,
    pub marking: EntityMarking,
    pub capabilities: u32,
    pub variable_parameters: Vec<VariableParameter>,
}

impl Default for EntityStatePdu {
    fn default() -> Self {
        Self {
            header: PduHeader::new(
                PduType::EntityState,
                ProtocolFamily::EntityInformationInteraction,
            ),
            entity_id: EntityId::default(),
            force_id: ForceId::Other,
            entity_type: EntityType::default(),
            alternative_entity_type: EntityType::default(),
            entity_linear_velocity: Vector3Float::default(),
            entity_location: Vector3Double::default(),
            entity_orientation: EulerAngles::default(),
            entity_appearance: 0,
            dead_reckoning_parameters: DeadReckoningParameters::default(),
            marking: EntityMarking::default(),
            capabilities: 0,
            variable_parameters: Vec::new(),
        }
    }
}

impl Marshal for EntityStatePdu {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        // Write header with correct length
        let mut header = self.header;
        header.pdu_length = self.marshalled_size() as u16;
        header.marshal(w)?;

        self.entity_id.marshal(w)?;
        self.force_id.marshal(w)?;
        w.write_all(&[self.variable_parameters.len() as u8])?;
        self.entity_type.marshal(w)?;
        self.alternative_entity_type.marshal(w)?;
        self.entity_linear_velocity.marshal(w)?;
        self.entity_location.marshal(w)?;
        self.entity_orientation.marshal(w)?;
        w.write_all(&self.entity_appearance.to_be_bytes())?;
        self.dead_reckoning_parameters.marshal(w)?;
        self.marking.marshal(w)?;
        w.write_all(&self.capabilities.to_be_bytes())?;
        for param in &self.variable_parameters {
            param.marshal(w)?;
        }
        Ok(())
    }
}

impl Unmarshal for EntityStatePdu {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let header = PduHeader::unmarshal(r)?;
        Self::unmarshal_body(r, header)
    }
}

impl EntityStatePdu {
    pub fn unmarshal_body(r: &mut impl Read, header: PduHeader) -> io::Result<Self> {
        let entity_id = EntityId::unmarshal(r)?;
        let force_id = ForceId::unmarshal(r)?;

        let mut buf1 = [0u8; 1];
        r.read_exact(&mut buf1)?;
        let num_variable_params = buf1[0];

        let entity_type = EntityType::unmarshal(r)?;
        let alternative_entity_type = EntityType::unmarshal(r)?;
        let entity_linear_velocity = Vector3Float::unmarshal(r)?;
        let entity_location = Vector3Double::unmarshal(r)?;
        let entity_orientation = EulerAngles::unmarshal(r)?;

        let mut buf4 = [0u8; 4];
        r.read_exact(&mut buf4)?;
        let entity_appearance = u32::from_be_bytes(buf4);

        let dead_reckoning_parameters = DeadReckoningParameters::unmarshal(r)?;
        let marking = EntityMarking::unmarshal(r)?;

        r.read_exact(&mut buf4)?;
        let capabilities = u32::from_be_bytes(buf4);

        let mut variable_parameters = Vec::with_capacity(num_variable_params as usize);
        for _ in 0..num_variable_params {
            variable_parameters.push(VariableParameter::unmarshal(r)?);
        }

        Ok(Self {
            header,
            entity_id,
            force_id,
            entity_type,
            alternative_entity_type,
            entity_linear_velocity,
            entity_location,
            entity_orientation,
            entity_appearance,
            dead_reckoning_parameters,
            marking,
            capabilities,
            variable_parameters,
        })
    }
}

impl PduSize for EntityStatePdu {
    fn marshalled_size(&self) -> usize {
        self.header.marshalled_size() // 12
            + self.entity_id.marshalled_size() // 6
            + 1 // force_id
            + 1 // numberOfVariableParameters
            + self.entity_type.marshalled_size() // 8
            + self.alternative_entity_type.marshalled_size() // 8
            + self.entity_linear_velocity.marshalled_size() // 12
            + self.entity_location.marshalled_size() // 24
            + self.entity_orientation.marshalled_size() // 12
            + 4 // entity_appearance
            + self.dead_reckoning_parameters.marshalled_size() // 40
            + self.marking.marshalled_size() // 12
            + 4 // capabilities
            + self.variable_parameters.iter()
                .map(|p| p.marshalled_size())
                .sum::<usize>()
        // Fixed portion: 12 + 6 + 1 + 1 + 8 + 8 + 12 + 24 + 12 + 4 + 40 + 12 + 4 = 144
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enumerations::{
        Country, EntityKind, PlatformDomain, ProtocolVersion, VariableParameterRecordType,
    };
    use std::io::Cursor;

    #[test]
    fn default_size() {
        let pdu = EntityStatePdu::default();
        assert_eq!(pdu.marshalled_size(), 144);
    }

    #[test]
    fn round_trip_minimal() {
        let original = EntityStatePdu {
            entity_id: EntityId {
                simulation_address: SimulationAddress {
                    site: 1,
                    application: 2,
                },
                entity_number: 3,
            },
            force_id: ForceId::Friendly,
            entity_type: EntityType {
                entity_kind: EntityKind::Platform,
                domain: PlatformDomain::Land,
                country: Country::UnitedStatesOfAmerica,
                category: 1,
                subcategory: 1,
                specific: 2,
                extra: 0,
            },
            marking: EntityMarking::from_ascii("TANK01"),
            ..EntityStatePdu::default()
        };

        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());
        assert_eq!(buf.len(), 144);

        // Verify header length field
        let header_len = u16::from_be_bytes([buf[8], buf[9]]);
        assert_eq!(header_len as usize, buf.len());

        let decoded = EntityStatePdu::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original.entity_id, decoded.entity_id);
        assert_eq!(original.force_id, decoded.force_id);
        assert_eq!(original.entity_type, decoded.entity_type);
        assert_eq!(original.marking, decoded.marking);
    }

    #[test]
    fn round_trip_with_variable_params() {
        let mut pdu = EntityStatePdu::default();
        pdu.variable_parameters.push(VariableParameter {
            record_type: VariableParameterRecordType::ArticulatedPart,
            record_specific_fields: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        });
        pdu.variable_parameters.push(VariableParameter {
            record_type: VariableParameterRecordType::AttachedPart,
            record_specific_fields: [0; 15],
        });

        let mut buf = Vec::new();
        pdu.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 144 + 32); // 2 * 16 bytes

        let decoded = EntityStatePdu::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(pdu.variable_parameters.len(), decoded.variable_parameters.len());
        assert_eq!(pdu.variable_parameters[0], decoded.variable_parameters[0]);
    }

    #[test]
    fn header_fields() {
        let pdu = EntityStatePdu::default();
        assert_eq!(pdu.header.protocol_version, ProtocolVersion::Ieee1278_1_2012);
        assert_eq!(pdu.header.pdu_type, PduType::EntityState);
        assert_eq!(
            pdu.header.protocol_family,
            ProtocolFamily::EntityInformationInteraction
        );
    }
}
