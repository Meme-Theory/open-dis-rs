use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::common::*;
use crate::enumerations::{PduType, ProtocolFamily};
use crate::pdu::PduHeader;
use std::io::{self, Read, Write};

/// Entity State Update PDU (pduType=67, family=1).
/// Abbreviated version of EntityStatePdu for high-frequency updates.
#[derive(Debug, Clone, PartialEq)]
pub struct EntityStateUpdatePdu {
    pub header: PduHeader,
    pub entity_id: EntityId,
    pub padding1: u8,
    pub entity_linear_velocity: Vector3Float,
    pub entity_location: Vector3Double,
    pub entity_orientation: EulerAngles,
    pub entity_appearance: u32,
    pub variable_parameters: Vec<VariableParameter>,
}

impl Default for EntityStateUpdatePdu {
    fn default() -> Self {
        Self {
            header: PduHeader::new(
                PduType::EntityStateUpdate,
                ProtocolFamily::EntityInformationInteraction,
            ),
            entity_id: EntityId::default(),
            padding1: 0,
            entity_linear_velocity: Vector3Float::default(),
            entity_location: Vector3Double::default(),
            entity_orientation: EulerAngles::default(),
            entity_appearance: 0,
            variable_parameters: Vec::new(),
        }
    }
}

impl Marshal for EntityStateUpdatePdu {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        let mut header = self.header;
        header.pdu_length = self.marshalled_size() as u16;
        header.marshal(w)?;

        self.entity_id.marshal(w)?;
        w.write_all(&[self.padding1])?;
        w.write_all(&[self.variable_parameters.len() as u8])?;
        self.entity_linear_velocity.marshal(w)?;
        self.entity_location.marshal(w)?;
        self.entity_orientation.marshal(w)?;
        w.write_all(&self.entity_appearance.to_be_bytes())?;
        for param in &self.variable_parameters {
            param.marshal(w)?;
        }
        Ok(())
    }
}

impl Unmarshal for EntityStateUpdatePdu {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let header = PduHeader::unmarshal(r)?;
        Self::unmarshal_body(r, header)
    }
}

impl EntityStateUpdatePdu {
    pub fn unmarshal_body(r: &mut impl Read, header: PduHeader) -> io::Result<Self> {
        let entity_id = EntityId::unmarshal(r)?;

        let mut buf1 = [0u8; 1];
        r.read_exact(&mut buf1)?;
        let padding1 = buf1[0];
        r.read_exact(&mut buf1)?;
        let num_variable_params = buf1[0];

        let entity_linear_velocity = Vector3Float::unmarshal(r)?;
        let entity_location = Vector3Double::unmarshal(r)?;
        let entity_orientation = EulerAngles::unmarshal(r)?;

        let mut buf4 = [0u8; 4];
        r.read_exact(&mut buf4)?;
        let entity_appearance = u32::from_be_bytes(buf4);

        let mut variable_parameters = Vec::with_capacity(num_variable_params as usize);
        for _ in 0..num_variable_params {
            variable_parameters.push(VariableParameter::unmarshal(r)?);
        }

        Ok(Self {
            header,
            entity_id,
            padding1,
            entity_linear_velocity,
            entity_location,
            entity_orientation,
            entity_appearance,
            variable_parameters,
        })
    }
}

impl PduSize for EntityStateUpdatePdu {
    fn marshalled_size(&self) -> usize {
        12  // header
        + 6 // entity_id
        + 1 // padding1
        + 1 // numberOfVariableParameters
        + 12 // entity_linear_velocity
        + 24 // entity_location
        + 12 // entity_orientation
        + 4  // entity_appearance
        + self.variable_parameters.iter()
            .map(|p| p.marshalled_size())
            .sum::<usize>()
        // Fixed portion: 72
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn size_no_params() {
        let pdu = EntityStateUpdatePdu::default();
        assert_eq!(pdu.marshalled_size(), 72);
    }

    #[test]
    fn round_trip() {
        let mut original = EntityStateUpdatePdu {
            entity_id: EntityId {
                simulation_address: SimulationAddress { site: 1, application: 2 },
                entity_number: 3,
            },
            entity_linear_velocity: Vector3Float { x: 10.0, y: 0.0, z: 0.0 },
            entity_location: Vector3Double {
                x: 1115468.61,
                y: -4844986.35,
                z: 3983243.38,
            },
            ..EntityStateUpdatePdu::default()
        };

        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 72);

        original.header.pdu_length = original.marshalled_size() as u16;
        let decoded = EntityStateUpdatePdu::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }
}
