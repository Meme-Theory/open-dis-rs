use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::enumerations::EntityMarkingCharacterSet;
use std::io::{self, Read, Write};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct EntityMarking {
    pub character_set: EntityMarkingCharacterSet,
    pub characters: [u8; 11],
}

impl EntityMarking {
    /// Create a marking from an ASCII string. Truncates to 11 bytes, pads with zeros.
    pub fn from_ascii(s: &str) -> Self {
        let mut characters = [0u8; 11];
        let bytes = s.as_bytes();
        let len = bytes.len().min(11);
        characters[..len].copy_from_slice(&bytes[..len]);
        Self {
            character_set: EntityMarkingCharacterSet::Ascii,
            characters,
        }
    }

    /// Return the marking as a trimmed ASCII string.
    pub fn as_str(&self) -> &str {
        let len = self
            .characters
            .iter()
            .rposition(|&b| b != 0)
            .map(|i| i + 1)
            .unwrap_or(0);
        std::str::from_utf8(&self.characters[..len]).unwrap_or("")
    }
}

impl Marshal for EntityMarking {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        self.character_set.marshal(w)?;
        w.write_all(&self.characters)?;
        Ok(())
    }
}

impl Unmarshal for EntityMarking {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let character_set = EntityMarkingCharacterSet::unmarshal(r)?;
        let mut characters = [0u8; 11];
        r.read_exact(&mut characters)?;
        Ok(Self {
            character_set,
            characters,
        })
    }
}

impl PduSize for EntityMarking {
    fn marshalled_size(&self) -> usize {
        12
    }
}

impl std::fmt::Display for EntityMarking {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = EntityMarking::from_ascii("TANK01");
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());
        let decoded = EntityMarking::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn ascii_conversion() {
        let marking = EntityMarking::from_ascii("TANK01");
        assert_eq!(marking.character_set, EntityMarkingCharacterSet::Ascii);
        assert_eq!(marking.as_str(), "TANK01");
    }

    #[test]
    fn truncation() {
        let marking = EntityMarking::from_ascii("ABCDEFGHIJKLMNO");
        assert_eq!(marking.as_str(), "ABCDEFGHIJK"); // 11 chars max
    }

    #[test]
    fn display() {
        let marking = EntityMarking::from_ascii("BLUE1");
        assert_eq!(format!("{}", marking), "BLUE1");
    }
}
