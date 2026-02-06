use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::common::Vector3Float;
use crate::enumerations::DeadReckoningAlgorithm;
use std::io::{self, Read, Write};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct DeadReckoningParameters {
    pub dead_reckoning_algorithm: DeadReckoningAlgorithm,
    pub parameters: [u8; 15],
    pub entity_linear_acceleration: Vector3Float,
    pub entity_angular_velocity: Vector3Float,
}

impl Marshal for DeadReckoningParameters {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        self.dead_reckoning_algorithm.marshal(w)?;
        w.write_all(&self.parameters)?;
        self.entity_linear_acceleration.marshal(w)?;
        self.entity_angular_velocity.marshal(w)?;
        Ok(())
    }
}

impl Unmarshal for DeadReckoningParameters {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let dead_reckoning_algorithm = DeadReckoningAlgorithm::unmarshal(r)?;
        let mut parameters = [0u8; 15];
        r.read_exact(&mut parameters)?;
        let entity_linear_acceleration = Vector3Float::unmarshal(r)?;
        let entity_angular_velocity = Vector3Float::unmarshal(r)?;
        Ok(Self {
            dead_reckoning_algorithm,
            parameters,
            entity_linear_acceleration,
            entity_angular_velocity,
        })
    }
}

impl PduSize for DeadReckoningParameters {
    fn marshalled_size(&self) -> usize {
        40 // 1 + 15 + 12 + 12
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = DeadReckoningParameters {
            dead_reckoning_algorithm: DeadReckoningAlgorithm::Drm,
            parameters: [0u8; 15],
            entity_linear_acceleration: Vector3Float {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            entity_angular_velocity: Vector3Float {
                x: 0.1,
                y: 0.2,
                z: 0.3,
            },
        };
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());
        assert_eq!(buf.len(), 40);
        let decoded = DeadReckoningParameters::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }
}
