use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::common::EntityType;
use crate::enumerations::{FuseType, WarheadType};
use std::io::{self, Read, Write};

/// Munition descriptor (also known as BurstDescriptor in DIS 5/6).
/// Describes the type and characteristics of a munition.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MunitionDescriptor {
    pub munition_type: EntityType,
    pub warhead: WarheadType,
    pub fuse: FuseType,
    pub quantity: u16,
    pub rate: u16,
}

impl Marshal for MunitionDescriptor {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        self.munition_type.marshal(w)?;
        self.warhead.marshal(w)?;
        self.fuse.marshal(w)?;
        w.write_all(&self.quantity.to_be_bytes())?;
        w.write_all(&self.rate.to_be_bytes())?;
        Ok(())
    }
}

impl Unmarshal for MunitionDescriptor {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let munition_type = EntityType::unmarshal(r)?;
        let warhead = WarheadType::unmarshal(r)?;
        let fuse = FuseType::unmarshal(r)?;
        let mut buf2 = [0u8; 2];
        r.read_exact(&mut buf2)?;
        let quantity = u16::from_be_bytes(buf2);
        r.read_exact(&mut buf2)?;
        let rate = u16::from_be_bytes(buf2);
        Ok(Self {
            munition_type,
            warhead,
            fuse,
            quantity,
            rate,
        })
    }
}

impl PduSize for MunitionDescriptor {
    fn marshalled_size(&self) -> usize {
        16 // EntityType(8) + WarheadType(2) + FuseType(2) + u16(2) + u16(2) = 16
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enumerations::{Country, EntityKind, PlatformDomain};
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = MunitionDescriptor {
            munition_type: EntityType {
                entity_kind: EntityKind::Munition,
                domain: PlatformDomain::Other,
                country: Country::UnitedStatesOfAmerica,
                category: 2,
                subcategory: 2,
                specific: 0,
                extra: 0,
            },
            warhead: WarheadType::HighExplosive,
            fuse: FuseType::Contact,
            quantity: 1,
            rate: 0,
        };
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());
        assert_eq!(buf.len(), 16);
        let decoded = MunitionDescriptor::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }
}
