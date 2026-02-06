use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::common::SimulationAddress;
use std::io::{self, Read, Write};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntityId {
    pub simulation_address: SimulationAddress,
    pub entity_number: u16,
}

impl Marshal for EntityId {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        self.simulation_address.marshal(w)?;
        w.write_all(&self.entity_number.to_be_bytes())?;
        Ok(())
    }
}

impl Unmarshal for EntityId {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let simulation_address = SimulationAddress::unmarshal(r)?;
        let mut buf2 = [0u8; 2];
        r.read_exact(&mut buf2)?;
        let entity_number = u16::from_be_bytes(buf2);
        Ok(Self {
            simulation_address,
            entity_number,
        })
    }
}

impl PduSize for EntityId {
    fn marshalled_size(&self) -> usize {
        6
    }
}

impl std::fmt::Display for EntityId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}.{}.{}",
            self.simulation_address.site,
            self.simulation_address.application,
            self.entity_number
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = EntityId {
            simulation_address: SimulationAddress {
                site: 1,
                application: 2,
            },
            entity_number: 42,
        };
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());
        let decoded = EntityId::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn wire_format() {
        let id = EntityId {
            simulation_address: SimulationAddress {
                site: 0x0001,
                application: 0x0002,
            },
            entity_number: 0x002A,
        };
        let mut buf = Vec::new();
        id.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0x00, 0x01, 0x00, 0x02, 0x00, 0x2A]);
    }

    #[test]
    fn display() {
        let id = EntityId {
            simulation_address: SimulationAddress {
                site: 1,
                application: 2,
            },
            entity_number: 42,
        };
        assert_eq!(format!("{}", id), "1.2.42");
    }
}
