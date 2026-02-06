use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Radio Subcategory [UID 23] (SISO-REF-010 uid 23)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum RadioSubcategory {
    #[default]
    Other = 0,
    JointElectronicsTypeDesignationSystem = 1,
    ManufacturerDesignation = 2,
    NationalDesignation = 3,
    JetdsArcSet1 = 11,
    JetdsArcSet2 = 12,
    JetdsArcSet3 = 13,
    JetdsArcSet4 = 14,
    JetdsBrcSet1 = 15,
    JetdsBrcSet2 = 16,
    JetdsBrcSet3 = 17,
    JetdsBrcSet4 = 18,
    JetdsCrcSet1 = 19,
    JetdsCrcSet2 = 20,
    JetdsCrcSet3 = 21,
    JetdsCrcSet4 = 22,
    JetdsDrcSet1 = 23,
    JetdsDrcSet2 = 24,
    JetdsDrcSet3 = 25,
    JetdsDrcSet4 = 26,
    JetdsFrcSet1 = 27,
    JetdsFrcSet2 = 28,
    JetdsFrcSet3 = 29,
    JetdsFrcSet4 = 30,
    JetdsGrcSet1 = 31,
    JetdsGrcSet2 = 32,
    JetdsGrcSet3 = 33,
    JetdsGrcSet4 = 34,
    JetdsKrcSet1 = 35,
    JetdsKrcSet2 = 36,
    JetdsKrcSet3 = 37,
    JetdsKrcSet4 = 38,
    JetdsMrcSet1 = 39,
    JetdsMrcSet2 = 40,
    JetdsMrcSet3 = 41,
    JetdsMrcSet4 = 42,
    JetdsPrcSet1 = 43,
    JetdsPrcSet2 = 44,
    JetdsPrcSet3 = 45,
    JetdsPrcSet4 = 46,
    JetdsSrcSet1 = 47,
    JetdsSrcSet2 = 48,
    JetdsSrcSet3 = 49,
    JetdsSrcSet4 = 50,
    JetdsTrcSet1 = 51,
    JetdsTrcSet2 = 52,
    JetdsTrcSet3 = 53,
    JetdsTrcSet4 = 54,
    JetdsVrcSet1 = 55,
    JetdsVrcSet2 = 56,
    JetdsVrcSet3 = 57,
    JetdsVrcSet4 = 58,
    JetdsWrcSet1 = 59,
    JetdsWrcSet2 = 60,
    JetdsWrcSet3 = 61,
    JetdsWrcSet4 = 62,
    JetdsZrcSet1 = 63,
    JetdsZrcSet2 = 64,
    JetdsZrcSet3 = 65,
    JetdsZrcSet4 = 66,
}

impl RadioSubcategory {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::JointElectronicsTypeDesignationSystem),
            2 => Some(Self::ManufacturerDesignation),
            3 => Some(Self::NationalDesignation),
            11 => Some(Self::JetdsArcSet1),
            12 => Some(Self::JetdsArcSet2),
            13 => Some(Self::JetdsArcSet3),
            14 => Some(Self::JetdsArcSet4),
            15 => Some(Self::JetdsBrcSet1),
            16 => Some(Self::JetdsBrcSet2),
            17 => Some(Self::JetdsBrcSet3),
            18 => Some(Self::JetdsBrcSet4),
            19 => Some(Self::JetdsCrcSet1),
            20 => Some(Self::JetdsCrcSet2),
            21 => Some(Self::JetdsCrcSet3),
            22 => Some(Self::JetdsCrcSet4),
            23 => Some(Self::JetdsDrcSet1),
            24 => Some(Self::JetdsDrcSet2),
            25 => Some(Self::JetdsDrcSet3),
            26 => Some(Self::JetdsDrcSet4),
            27 => Some(Self::JetdsFrcSet1),
            28 => Some(Self::JetdsFrcSet2),
            29 => Some(Self::JetdsFrcSet3),
            30 => Some(Self::JetdsFrcSet4),
            31 => Some(Self::JetdsGrcSet1),
            32 => Some(Self::JetdsGrcSet2),
            33 => Some(Self::JetdsGrcSet3),
            34 => Some(Self::JetdsGrcSet4),
            35 => Some(Self::JetdsKrcSet1),
            36 => Some(Self::JetdsKrcSet2),
            37 => Some(Self::JetdsKrcSet3),
            38 => Some(Self::JetdsKrcSet4),
            39 => Some(Self::JetdsMrcSet1),
            40 => Some(Self::JetdsMrcSet2),
            41 => Some(Self::JetdsMrcSet3),
            42 => Some(Self::JetdsMrcSet4),
            43 => Some(Self::JetdsPrcSet1),
            44 => Some(Self::JetdsPrcSet2),
            45 => Some(Self::JetdsPrcSet3),
            46 => Some(Self::JetdsPrcSet4),
            47 => Some(Self::JetdsSrcSet1),
            48 => Some(Self::JetdsSrcSet2),
            49 => Some(Self::JetdsSrcSet3),
            50 => Some(Self::JetdsSrcSet4),
            51 => Some(Self::JetdsTrcSet1),
            52 => Some(Self::JetdsTrcSet2),
            53 => Some(Self::JetdsTrcSet3),
            54 => Some(Self::JetdsTrcSet4),
            55 => Some(Self::JetdsVrcSet1),
            56 => Some(Self::JetdsVrcSet2),
            57 => Some(Self::JetdsVrcSet3),
            58 => Some(Self::JetdsVrcSet4),
            59 => Some(Self::JetdsWrcSet1),
            60 => Some(Self::JetdsWrcSet2),
            61 => Some(Self::JetdsWrcSet3),
            62 => Some(Self::JetdsWrcSet4),
            63 => Some(Self::JetdsZrcSet1),
            64 => Some(Self::JetdsZrcSet2),
            65 => Some(Self::JetdsZrcSet3),
            66 => Some(Self::JetdsZrcSet4),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::JointElectronicsTypeDesignationSystem => "Joint Electronics Type Designation System (JETDS) Non-specific Series",
            Self::ManufacturerDesignation => "Manufacturer Designation",
            Self::NationalDesignation => "National Designation",
            Self::JetdsArcSet1 => "JETDS ARC Set 1",
            Self::JetdsArcSet2 => "JETDS ARC Set 2",
            Self::JetdsArcSet3 => "JETDS ARC Set 3",
            Self::JetdsArcSet4 => "JETDS ARC Set 4",
            Self::JetdsBrcSet1 => "JETDS BRC Set 1",
            Self::JetdsBrcSet2 => "JETDS BRC Set 2",
            Self::JetdsBrcSet3 => "JETDS BRC Set 3",
            Self::JetdsBrcSet4 => "JETDS BRC Set 4",
            Self::JetdsCrcSet1 => "JETDS CRC Set 1",
            Self::JetdsCrcSet2 => "JETDS CRC Set 2",
            Self::JetdsCrcSet3 => "JETDS CRC Set 3",
            Self::JetdsCrcSet4 => "JETDS CRC Set 4",
            Self::JetdsDrcSet1 => "JETDS DRC Set 1",
            Self::JetdsDrcSet2 => "JETDS DRC Set 2",
            Self::JetdsDrcSet3 => "JETDS DRC Set 3",
            Self::JetdsDrcSet4 => "JETDS DRC Set 4",
            Self::JetdsFrcSet1 => "JETDS FRC Set 1",
            Self::JetdsFrcSet2 => "JETDS FRC Set 2",
            Self::JetdsFrcSet3 => "JETDS FRC Set 3",
            Self::JetdsFrcSet4 => "JETDS FRC Set 4",
            Self::JetdsGrcSet1 => "JETDS GRC Set 1",
            Self::JetdsGrcSet2 => "JETDS GRC Set 2",
            Self::JetdsGrcSet3 => "JETDS GRC Set 3",
            Self::JetdsGrcSet4 => "JETDS GRC Set 4",
            Self::JetdsKrcSet1 => "JETDS KRC Set 1",
            Self::JetdsKrcSet2 => "JETDS KRC Set 2",
            Self::JetdsKrcSet3 => "JETDS KRC Set 3",
            Self::JetdsKrcSet4 => "JETDS KRC Set 4",
            Self::JetdsMrcSet1 => "JETDS MRC Set 1",
            Self::JetdsMrcSet2 => "JETDS MRC Set 2",
            Self::JetdsMrcSet3 => "JETDS MRC Set 3",
            Self::JetdsMrcSet4 => "JETDS MRC Set 4",
            Self::JetdsPrcSet1 => "JETDS PRC Set 1",
            Self::JetdsPrcSet2 => "JETDS PRC Set 2",
            Self::JetdsPrcSet3 => "JETDS PRC Set 3",
            Self::JetdsPrcSet4 => "JETDS PRC Set 4",
            Self::JetdsSrcSet1 => "JETDS SRC Set 1",
            Self::JetdsSrcSet2 => "JETDS SRC Set 2",
            Self::JetdsSrcSet3 => "JETDS SRC Set 3",
            Self::JetdsSrcSet4 => "JETDS SRC Set 4",
            Self::JetdsTrcSet1 => "JETDS TRC Set 1",
            Self::JetdsTrcSet2 => "JETDS TRC Set 2",
            Self::JetdsTrcSet3 => "JETDS TRC Set 3",
            Self::JetdsTrcSet4 => "JETDS TRC Set 4",
            Self::JetdsVrcSet1 => "JETDS VRC Set 1",
            Self::JetdsVrcSet2 => "JETDS VRC Set 2",
            Self::JetdsVrcSet3 => "JETDS VRC Set 3",
            Self::JetdsVrcSet4 => "JETDS VRC Set 4",
            Self::JetdsWrcSet1 => "JETDS WRC Set 1",
            Self::JetdsWrcSet2 => "JETDS WRC Set 2",
            Self::JetdsWrcSet3 => "JETDS WRC Set 3",
            Self::JetdsWrcSet4 => "JETDS WRC Set 4",
            Self::JetdsZrcSet1 => "JETDS ZRC Set 1",
            Self::JetdsZrcSet2 => "JETDS ZRC Set 2",
            Self::JetdsZrcSet3 => "JETDS ZRC Set 3",
            Self::JetdsZrcSet4 => "JETDS ZRC Set 4",
        }
    }
}


impl Marshal for RadioSubcategory {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for RadioSubcategory {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for RadioSubcategory {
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
        let original = RadioSubcategory::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = RadioSubcategory::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = RadioSubcategory::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, RadioSubcategory::Other);
    }
}
