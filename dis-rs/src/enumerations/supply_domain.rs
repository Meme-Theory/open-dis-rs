use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Supply Domain [UID 600] (SISO-REF-010 uid 600)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SupplyDomain {
    #[default]
    NotUsed = 0,
    Class1Subsistence = 1,
    Class2 = 2,
    Class3PetroleumOilsLubricants = 3,
    Class4ConstructionMaterials = 4,
    Class5Ammunition = 5,
    Class6PersonnelDemandItems = 6,
    Class7MajorItems = 7,
    Class8MedicalMaterial = 8,
    Class9RepairPartsAndComponents = 9,
    Class10 = 10,
    Class11Supplies = 11,
    Class12SlingLoads = 12,
}

impl SupplyDomain {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotUsed),
            1 => Some(Self::Class1Subsistence),
            2 => Some(Self::Class2),
            3 => Some(Self::Class3PetroleumOilsLubricants),
            4 => Some(Self::Class4ConstructionMaterials),
            5 => Some(Self::Class5Ammunition),
            6 => Some(Self::Class6PersonnelDemandItems),
            7 => Some(Self::Class7MajorItems),
            8 => Some(Self::Class8MedicalMaterial),
            9 => Some(Self::Class9RepairPartsAndComponents),
            10 => Some(Self::Class10),
            11 => Some(Self::Class11Supplies),
            12 => Some(Self::Class12SlingLoads),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotUsed => "Not Used",
            Self::Class1Subsistence => "Class 1 - Subsistence",
            Self::Class2 => "Class 2 - Clothing, Individual Equipment, Tools, Admin. Supplies",
            Self::Class3PetroleumOilsLubricants => "Class 3 - Petroleum, Oils, Lubricants",
            Self::Class4ConstructionMaterials => "Class 4 - Construction Materials",
            Self::Class5Ammunition => "Class 5 - Ammunition",
            Self::Class6PersonnelDemandItems => "Class 6 - Personnel Demand Items",
            Self::Class7MajorItems => "Class 7 - Major Items",
            Self::Class8MedicalMaterial => "Class 8 - Medical Material",
            Self::Class9RepairPartsAndComponents => "Class 9 - Repair Parts and Components",
            Self::Class10 => "Class 10 - Material to Support Non-Military Programs",
            Self::Class11Supplies => "Class 11 - Supplies (Non Doctrinal)",
            Self::Class12SlingLoads => "Class 12 - Sling Loads (Non Doctrinal)",
        }
    }
}


impl Marshal for SupplyDomain {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SupplyDomain {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotUsed))
    }
}

impl PduSize for SupplyDomain {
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
        let original = SupplyDomain::NotUsed;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SupplyDomain::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SupplyDomain::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SupplyDomain::NotUsed);
    }
}
