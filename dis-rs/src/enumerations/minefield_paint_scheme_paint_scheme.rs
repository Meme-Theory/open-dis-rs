use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Minefield Paint Scheme-Paint Scheme [UID 425] (SISO-REF-010 uid 425)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MinefieldPaintSchemePaintScheme {
    #[default]
    Other = 0,
    Standard = 1,
    CamouflageDesert = 2,
    CamouflageJungle = 3,
    CamouflageSnow = 4,
    CamouflageGravel = 5,
    CamouflagePavement = 6,
    CamouflageSand = 7,
    NaturalWood = 8,
    Clear = 9,
    Red = 10,
    Blue = 11,
    Green = 12,
    Olive = 13,
    White = 14,
    Tan = 15,
    Black = 16,
    Yellow = 17,
    Brown = 18,
}

impl MinefieldPaintSchemePaintScheme {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::Standard),
            2 => Some(Self::CamouflageDesert),
            3 => Some(Self::CamouflageJungle),
            4 => Some(Self::CamouflageSnow),
            5 => Some(Self::CamouflageGravel),
            6 => Some(Self::CamouflagePavement),
            7 => Some(Self::CamouflageSand),
            8 => Some(Self::NaturalWood),
            9 => Some(Self::Clear),
            10 => Some(Self::Red),
            11 => Some(Self::Blue),
            12 => Some(Self::Green),
            13 => Some(Self::Olive),
            14 => Some(Self::White),
            15 => Some(Self::Tan),
            16 => Some(Self::Black),
            17 => Some(Self::Yellow),
            18 => Some(Self::Brown),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::Standard => "Standard",
            Self::CamouflageDesert => "Camouflage Desert",
            Self::CamouflageJungle => "Camouflage Jungle",
            Self::CamouflageSnow => "Camouflage Snow",
            Self::CamouflageGravel => "Camouflage Gravel",
            Self::CamouflagePavement => "Camouflage Pavement",
            Self::CamouflageSand => "Camouflage Sand",
            Self::NaturalWood => "Natural Wood",
            Self::Clear => "Clear",
            Self::Red => "Red",
            Self::Blue => "Blue",
            Self::Green => "Green",
            Self::Olive => "Olive",
            Self::White => "White",
            Self::Tan => "Tan",
            Self::Black => "Black",
            Self::Yellow => "Yellow",
            Self::Brown => "Brown",
        }
    }
}


impl Marshal for MinefieldPaintSchemePaintScheme {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for MinefieldPaintSchemePaintScheme {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for MinefieldPaintSchemePaintScheme {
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
        let original = MinefieldPaintSchemePaintScheme::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = MinefieldPaintSchemePaintScheme::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = MinefieldPaintSchemePaintScheme::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, MinefieldPaintSchemePaintScheme::Other);
    }
}
