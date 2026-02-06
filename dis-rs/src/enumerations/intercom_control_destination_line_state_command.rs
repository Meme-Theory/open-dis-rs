use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Intercom Control-Destination Line State Command [UID 184] (SISO-REF-010 uid 184)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IntercomControlDestinationLineStateCommand {
    #[default]
    None = 0,
    SetLineStateTransmitting = 1,
    SetLineStateNotTransmitting = 2,
    ReturnToLocalLineStateControl = 3,
}

impl IntercomControlDestinationLineStateCommand {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::SetLineStateTransmitting),
            2 => Some(Self::SetLineStateNotTransmitting),
            3 => Some(Self::ReturnToLocalLineStateControl),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::SetLineStateTransmitting => "Set Line State - Transmitting",
            Self::SetLineStateNotTransmitting => "Set Line State - Not Transmitting",
            Self::ReturnToLocalLineStateControl => "Return to Local Line State Control",
        }
    }
}


impl Marshal for IntercomControlDestinationLineStateCommand {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IntercomControlDestinationLineStateCommand {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for IntercomControlDestinationLineStateCommand {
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
        let original = IntercomControlDestinationLineStateCommand::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IntercomControlDestinationLineStateCommand::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IntercomControlDestinationLineStateCommand::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IntercomControlDestinationLineStateCommand::None);
    }
}
