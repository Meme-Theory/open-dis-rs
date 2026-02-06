use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// DIS-Protocol Version [UID 3] (SISO-REF-010 uid 3)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ProtocolVersion {
    #[default]
    Other = 0,
    Dispduversion1_0may92 = 1,
    Ieee1278_1993 = 2,
    Disapplicationsversion2_0thirddraft28may1993 = 3,
    Disapplicationprotocolsversion2_0fourthdraftrevised16march1994 = 4,
    Ieee1278_1_1995 = 5,
    Ieee1278_1a1998 = 6,
    Ieee1278_1_2012 = 7,
    Ieee1278_1_202x = 8,
}

impl ProtocolVersion {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Dispduversion1_0may92),
            2 => Some(Self::Ieee1278_1993),
            3 => Some(Self::Disapplicationsversion2_0thirddraft28may1993),
            4 => Some(Self::Disapplicationprotocolsversion2_0fourthdraftrevised16march1994),
            5 => Some(Self::Ieee1278_1_1995),
            6 => Some(Self::Ieee1278_1a1998),
            7 => Some(Self::Ieee1278_1_2012),
            8 => Some(Self::Ieee1278_1_202x),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Dispduversion1_0may92 => "DIS PDU version 1.0 (May 92)",
            Self::Ieee1278_1993 => "IEEE 1278-1993",
            Self::Disapplicationsversion2_0thirddraft28may1993 => "DIS Applications Version 2.0 - Third Draft (28 May 1993)",
            Self::Disapplicationprotocolsversion2_0fourthdraftrevised16march1994 => "DIS Application Protocols Version 2.0 - Fourth Draft (Revised) (16 March 1994)",
            Self::Ieee1278_1_1995 => "IEEE 1278.1-1995",
            Self::Ieee1278_1a1998 => "IEEE 1278.1A-1998",
            Self::Ieee1278_1_2012 => "IEEE 1278.1-2012",
            Self::Ieee1278_1_202x => "IEEE 1278.1-202X",
        }
    }
}


impl Marshal for ProtocolVersion {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for ProtocolVersion {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for ProtocolVersion {
    fn marshalled_size(&self) -> usize {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = ProtocolVersion::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = ProtocolVersion::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = ProtocolVersion::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, ProtocolVersion::Other);
    }
}
