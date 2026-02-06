use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Vector3Double {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Marshal for Vector3Double {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.x.to_be_bytes())?;
        w.write_all(&self.y.to_be_bytes())?;
        w.write_all(&self.z.to_be_bytes())?;
        Ok(())
    }
}

impl Unmarshal for Vector3Double {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf8 = [0u8; 8];
        r.read_exact(&mut buf8)?;
        let x = f64::from_be_bytes(buf8);
        r.read_exact(&mut buf8)?;
        let y = f64::from_be_bytes(buf8);
        r.read_exact(&mut buf8)?;
        let z = f64::from_be_bytes(buf8);
        Ok(Self { x, y, z })
    }
}

impl PduSize for Vector3Double {
    fn marshalled_size(&self) -> usize {
        24
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        // ECEF coordinates for a location on earth (approx Washington DC)
        let original = Vector3Double {
            x: 1115468.61,
            y: -4844986.35,
            z: 3983243.38,
        };
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());
        let decoded = Vector3Double::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }
}
