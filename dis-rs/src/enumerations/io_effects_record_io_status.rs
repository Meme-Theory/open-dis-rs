use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IO Effects Record-IO Status [UID 290] (SISO-REF-010 uid 290)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IoEffectsRecordIoStatus {
    #[default]
    NoStatement = 0,
    EffectOnSender = 1,
    EffectOnReceiver = 2,
    EffectOnSenderAndReceiver = 3,
    EffectOnMessage = 4,
    EffectOnSenderAndMessage = 5,
    EffectOnReceiverAndMessage = 6,
    EffectOnSenderReceiverAndMessage = 7,
}

impl IoEffectsRecordIoStatus {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NoStatement),
            1 => Some(Self::EffectOnSender),
            2 => Some(Self::EffectOnReceiver),
            3 => Some(Self::EffectOnSenderAndReceiver),
            4 => Some(Self::EffectOnMessage),
            5 => Some(Self::EffectOnSenderAndMessage),
            6 => Some(Self::EffectOnReceiverAndMessage),
            7 => Some(Self::EffectOnSenderReceiverAndMessage),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NoStatement => "No Statement",
            Self::EffectOnSender => "Effect on Sender",
            Self::EffectOnReceiver => "Effect on Receiver",
            Self::EffectOnSenderAndReceiver => "Effect on Sender and Receiver",
            Self::EffectOnMessage => "Effect on Message",
            Self::EffectOnSenderAndMessage => "Effect on Sender and Message",
            Self::EffectOnReceiverAndMessage => "Effect on Receiver and Message",
            Self::EffectOnSenderReceiverAndMessage => "Effect on Sender, Receiver, and Message",
        }
    }
}


impl Marshal for IoEffectsRecordIoStatus {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IoEffectsRecordIoStatus {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NoStatement))
    }
}

impl PduSize for IoEffectsRecordIoStatus {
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
        let original = IoEffectsRecordIoStatus::NoStatement;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IoEffectsRecordIoStatus::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IoEffectsRecordIoStatus::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IoEffectsRecordIoStatus::NoStatement);
    }
}
