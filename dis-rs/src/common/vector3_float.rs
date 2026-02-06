use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Vector3Float {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Marshal for Vector3Float {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.x.to_be_bytes())?;
        w.write_all(&self.y.to_be_bytes())?;
        w.write_all(&self.z.to_be_bytes())?;
        Ok(())
    }
}

impl Unmarshal for Vector3Float {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf4 = [0u8; 4];
        r.read_exact(&mut buf4)?;
        let x = f32::from_be_bytes(buf4);
        r.read_exact(&mut buf4)?;
        let y = f32::from_be_bytes(buf4);
        r.read_exact(&mut buf4)?;
        let z = f32::from_be_bytes(buf4);
        Ok(Self { x, y, z })
    }
}

impl PduSize for Vector3Float {
    fn marshalled_size(&self) -> usize {
        12
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = Vector3Float {
            x: 1.5,
            y: -2.25,
            z: 100.0,
        };
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());
        let decoded = Vector3Float::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn zero_values() {
        let original = Vector3Float::default();
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 12);
        let decoded = Vector3Float::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }
}
