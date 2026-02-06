use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Transfer Control-Transfer Type [UID 224] (SISO-REF-010 uid 224)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TransferControlTransferType {
    #[default]
    Other = 0,
    PushTransferEntity = 1,
    AutomaticPullTransferEntity = 2,
    NotUsed = 3,
    PushTransferEnvironmentalProcess = 4,
    AutomaticPullTransferEnvironmentalProcess = 5,
    NotUsed2 = 6,
    CancelTransfer = 7,
    ManualPullTransferEntity = 8,
    ManualPullTransferEnvironmentalProcess = 9,
    RemoveEntity = 10,
}

impl TransferControlTransferType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::PushTransferEntity),
            2 => Some(Self::AutomaticPullTransferEntity),
            3 => Some(Self::NotUsed),
            4 => Some(Self::PushTransferEnvironmentalProcess),
            5 => Some(Self::AutomaticPullTransferEnvironmentalProcess),
            6 => Some(Self::NotUsed2),
            7 => Some(Self::CancelTransfer),
            8 => Some(Self::ManualPullTransferEntity),
            9 => Some(Self::ManualPullTransferEnvironmentalProcess),
            10 => Some(Self::RemoveEntity),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::PushTransferEntity => "Push Transfer - Entity",
            Self::AutomaticPullTransferEntity => "Automatic Pull Transfer - Entity",
            Self::NotUsed => "Not Used",
            Self::PushTransferEnvironmentalProcess => "Push Transfer - Environmental Process",
            Self::AutomaticPullTransferEnvironmentalProcess => "Automatic Pull Transfer - Environmental Process",
            Self::NotUsed2 => "Not Used",
            Self::CancelTransfer => "Cancel Transfer",
            Self::ManualPullTransferEntity => "Manual Pull Transfer - Entity",
            Self::ManualPullTransferEnvironmentalProcess => "Manual Pull Transfer - Environmental Process",
            Self::RemoveEntity => "Remove Entity",
        }
    }
}


impl Marshal for TransferControlTransferType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for TransferControlTransferType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for TransferControlTransferType {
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
        let original = TransferControlTransferType::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = TransferControlTransferType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = TransferControlTransferType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, TransferControlTransferType::Other);
    }
}
