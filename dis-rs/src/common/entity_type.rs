use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::enumerations::{Country, EntityKind, PlatformDomain};
use std::io::{self, Read, Write};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntityType {
    pub entity_kind: EntityKind,
    pub domain: PlatformDomain,
    pub country: Country,
    pub category: u8,
    pub subcategory: u8,
    pub specific: u8,
    pub extra: u8,
}

impl Marshal for EntityType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        self.entity_kind.marshal(w)?;
        self.domain.marshal(w)?;
        self.country.marshal(w)?;
        w.write_all(&[self.category])?;
        w.write_all(&[self.subcategory])?;
        w.write_all(&[self.specific])?;
        w.write_all(&[self.extra])?;
        Ok(())
    }
}

impl Unmarshal for EntityType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let entity_kind = EntityKind::unmarshal(r)?;
        let domain = PlatformDomain::unmarshal(r)?;
        let country = Country::unmarshal(r)?;
        let mut buf1 = [0u8; 1];
        r.read_exact(&mut buf1)?;
        let category = buf1[0];
        r.read_exact(&mut buf1)?;
        let subcategory = buf1[0];
        r.read_exact(&mut buf1)?;
        let specific = buf1[0];
        r.read_exact(&mut buf1)?;
        let extra = buf1[0];
        Ok(Self {
            entity_kind,
            domain,
            country,
            category,
            subcategory,
            specific,
            extra,
        })
    }
}

impl PduSize for EntityType {
    fn marshalled_size(&self) -> usize {
        8
    }
}

impl std::fmt::Display for EntityType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}.{}.{}.{}.{}.{}.{}",
            self.entity_kind.as_u8(),
            self.domain.as_u8(),
            self.country.0,
            self.category,
            self.subcategory,
            self.specific,
            self.extra
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = EntityType {
            entity_kind: EntityKind::Platform,
            domain: PlatformDomain::Air,
            country: Country::UnitedStatesOfAmerica,
            category: 1,
            subcategory: 2,
            specific: 3,
            extra: 0,
        };
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());
        let decoded = EntityType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn wire_format() {
        // M1A2 Abrams: Platform(1), Land(1), USA(225=0x00E1), Tank(1), M1(1), M1A2(2), 0
        let et = EntityType {
            entity_kind: EntityKind::Platform,
            domain: PlatformDomain::Land,
            country: Country::UnitedStatesOfAmerica,
            category: 1,
            subcategory: 1,
            specific: 2,
            extra: 0,
        };
        let mut buf = Vec::new();
        et.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0x01, 0x01, 0x00, 0xE1, 0x01, 0x01, 0x02, 0x00]);
    }
}
