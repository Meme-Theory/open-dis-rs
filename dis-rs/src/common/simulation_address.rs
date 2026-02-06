use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SimulationAddress {
    pub site: u16,
    pub application: u16,
}

impl Marshal for SimulationAddress {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.site.to_be_bytes())?;
        w.write_all(&self.application.to_be_bytes())?;
        Ok(())
    }
}

impl Unmarshal for SimulationAddress {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf2 = [0u8; 2];
        r.read_exact(&mut buf2)?;
        let site = u16::from_be_bytes(buf2);
        r.read_exact(&mut buf2)?;
        let application = u16::from_be_bytes(buf2);
        Ok(Self { site, application })
    }
}

impl PduSize for SimulationAddress {
    fn marshalled_size(&self) -> usize {
        4
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = SimulationAddress {
            site: 1,
            application: 2,
        };
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());
        let decoded = SimulationAddress::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn wire_format() {
        let addr = SimulationAddress {
            site: 0x0102,
            application: 0x0304,
        };
        let mut buf = Vec::new();
        addr.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0x01, 0x02, 0x03, 0x04]);
    }
}
