use crate::codec::{Marshal, PduSize, Unmarshal};
use crate::enumerations::VariableParameterRecordType;
use std::io::{self, Read, Write};

/// Variable parameter record (DIS 7). Each record is exactly 16 bytes on the wire:
/// 1 byte record type + 15 bytes record-specific fields.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct VariableParameter {
    pub record_type: VariableParameterRecordType,
    pub record_specific_fields: [u8; 15],
}

impl Marshal for VariableParameter {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        self.record_type.marshal(w)?;
        w.write_all(&self.record_specific_fields)?;
        Ok(())
    }
}

impl Unmarshal for VariableParameter {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let record_type = VariableParameterRecordType::unmarshal(r)?;
        let mut record_specific_fields = [0u8; 15];
        r.read_exact(&mut record_specific_fields)?;
        Ok(Self {
            record_type,
            record_specific_fields,
        })
    }
}

impl PduSize for VariableParameter {
    fn marshalled_size(&self) -> usize {
        16
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let mut fields = [0u8; 15];
        fields[0] = 0x01;
        fields[1] = 0x02;
        let original = VariableParameter {
            record_type: VariableParameterRecordType::AttachedPart,
            record_specific_fields: fields,
        };
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), original.marshalled_size());
        assert_eq!(buf.len(), 16);
        let decoded = VariableParameter::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }
}
