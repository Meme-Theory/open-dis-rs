use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct EulerAngles {
    pub psi: f32,
    pub theta: f32,
    pub phi: f32,
}

impl Marshal for EulerAngles {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.psi.to_be_bytes())?;
        w.write_all(&self.theta.to_be_bytes())?;
        w.write_all(&self.phi.to_be_bytes())?;
        Ok(())
    }
}

impl Unmarshal for EulerAngles {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf4 = [0u8; 4];
        r.read_exact(&mut buf4)?;
        let psi = f32::from_be_bytes(buf4);
        r.read_exact(&mut buf4)?;
        let theta = f32::from_be_bytes(buf4);
        r.read_exact(&mut buf4)?;
        let phi = f32::from_be_bytes(buf4);
        Ok(Self { psi, theta, phi })
    }
}

impl PduSize for EulerAngles {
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
        let original = EulerAngles {
            psi: 1.5707963,
            theta: 0.0,
            phi: -0.7853982,
        };
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());
        let decoded = EulerAngles::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }
}
