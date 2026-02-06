use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ClockTime {
    pub hour: u32,
    pub time_past_hour: u32,
}

impl Marshal for ClockTime {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.hour.to_be_bytes())?;
        w.write_all(&self.time_past_hour.to_be_bytes())?;
        Ok(())
    }
}

impl Unmarshal for ClockTime {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf4 = [0u8; 4];
        r.read_exact(&mut buf4)?;
        let hour = u32::from_be_bytes(buf4);
        r.read_exact(&mut buf4)?;
        let time_past_hour = u32::from_be_bytes(buf4);
        Ok(Self {
            hour,
            time_past_hour,
        })
    }
}

impl PduSize for ClockTime {
    fn marshalled_size(&self) -> usize {
        8
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = ClockTime {
            hour: 491232,
            time_past_hour: 1234567,
        };
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());
        let decoded = ClockTime::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }
}
