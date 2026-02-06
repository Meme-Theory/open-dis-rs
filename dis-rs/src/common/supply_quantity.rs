use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::common::EntityType;
use std::io::{self, Read, Write};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct SupplyQuantity {
    pub supply_type: EntityType,
    pub quantity: f32,
}

impl Marshal for SupplyQuantity {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        self.supply_type.marshal(w)?;
        w.write_all(&self.quantity.to_be_bytes())?;
        Ok(())
    }
}

impl Unmarshal for SupplyQuantity {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let supply_type = EntityType::unmarshal(r)?;
        let mut buf4 = [0u8; 4];
        r.read_exact(&mut buf4)?;
        let quantity = f32::from_be_bytes(buf4);
        Ok(Self {
            supply_type,
            quantity,
        })
    }
}

impl PduSize for SupplyQuantity {
    fn marshalled_size(&self) -> usize {
        12 // EntityType(8) + f32(4) = 12
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enumerations::{Country, EntityKind, PlatformDomain};
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = SupplyQuantity {
            supply_type: EntityType {
                entity_kind: EntityKind::Expendable,
                domain: PlatformDomain::Other,
                country: Country::UnitedStatesOfAmerica,
                category: 1,
                subcategory: 0,
                specific: 0,
                extra: 0,
            },
            quantity: 500.0,
        };
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());
        assert_eq!(buf.len(), 12);
        let decoded = SupplyQuantity::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }
}
