use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::common::SimulationAddress;
use std::io::{self, Read, Write};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EventId {
    pub simulation_address: SimulationAddress,
    pub event_number: u16,
}

impl Marshal for EventId {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        self.simulation_address.marshal(w)?;
        w.write_all(&self.event_number.to_be_bytes())?;
        Ok(())
    }
}

impl Unmarshal for EventId {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let simulation_address = SimulationAddress::unmarshal(r)?;
        let mut buf2 = [0u8; 2];
        r.read_exact(&mut buf2)?;
        let event_number = u16::from_be_bytes(buf2);
        Ok(Self {
            simulation_address,
            event_number,
        })
    }
}

impl PduSize for EventId {
    fn marshalled_size(&self) -> usize {
        6
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = EventId {
            simulation_address: SimulationAddress {
                site: 1,
                application: 2,
            },
            event_number: 100,
        };
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());
        let decoded = EventId::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }
}
