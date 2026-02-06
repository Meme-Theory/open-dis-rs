use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Seamark Topmark [UID 893] (SISO-REF-010 uid 893)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SeamarkTopmark {
    #[default]
    None = 0,
    ConePointUp = 1,
    ConePointDown = 2,
    Sphere = 3,
    _2Spheres = 4,
    Cylinder = 5,
    Board = 6,
    XShape = 7,
    UprightCross = 8,
    CubePointUp = 9,
    _2ConesPointToPoint = 10,
    _2ConesBaseToBase = 11,
    Rhombus = 12,
    _2Cones = 13,
    _2Cones2 = 14,
    BesomPointUp = 15,
    BesomPointDown = 16,
    Flag = 17,
    SphereOverRhombus = 18,
    Square = 19,
    RectangleHorizontal = 20,
    RectangleVertical = 21,
    TrapeziumUp = 22,
    TrapeziumDown = 23,
    TrianglePointUp = 24,
    TrianglePointDown = 25,
    Circle = 26,
    TwoUprightCrosses = 27,
    TShape = 28,
    TrianglePointingUpOverACircle = 29,
    UprightCrossOverACircle = 30,
    RhombusOverACircle = 31,
    CircleOverATrianglePointingUp = 32,
    OtherShape = 33,
}

impl SeamarkTopmark {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::ConePointUp),
            2 => Some(Self::ConePointDown),
            3 => Some(Self::Sphere),
            4 => Some(Self::_2Spheres),
            5 => Some(Self::Cylinder),
            6 => Some(Self::Board),
            7 => Some(Self::XShape),
            8 => Some(Self::UprightCross),
            9 => Some(Self::CubePointUp),
            10 => Some(Self::_2ConesPointToPoint),
            11 => Some(Self::_2ConesBaseToBase),
            12 => Some(Self::Rhombus),
            13 => Some(Self::_2Cones),
            14 => Some(Self::_2Cones2),
            15 => Some(Self::BesomPointUp),
            16 => Some(Self::BesomPointDown),
            17 => Some(Self::Flag),
            18 => Some(Self::SphereOverRhombus),
            19 => Some(Self::Square),
            20 => Some(Self::RectangleHorizontal),
            21 => Some(Self::RectangleVertical),
            22 => Some(Self::TrapeziumUp),
            23 => Some(Self::TrapeziumDown),
            24 => Some(Self::TrianglePointUp),
            25 => Some(Self::TrianglePointDown),
            26 => Some(Self::Circle),
            27 => Some(Self::TwoUprightCrosses),
            28 => Some(Self::TShape),
            29 => Some(Self::TrianglePointingUpOverACircle),
            30 => Some(Self::UprightCrossOverACircle),
            31 => Some(Self::RhombusOverACircle),
            32 => Some(Self::CircleOverATrianglePointingUp),
            33 => Some(Self::OtherShape),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::ConePointUp => "Cone, point up",
            Self::ConePointDown => "Cone, point down",
            Self::Sphere => "Sphere",
            Self::_2Spheres => "2 Spheres",
            Self::Cylinder => "Cylinder (can)",
            Self::Board => "Board",
            Self::XShape => "X-shape (St. Andrew's cross)",
            Self::UprightCross => "Upright cross (St George's cross)",
            Self::CubePointUp => "Cube, point up",
            Self::_2ConesPointToPoint => "2 cones, point to point",
            Self::_2ConesBaseToBase => "2 cones, base to base",
            Self::Rhombus => "Rhombus (diamond)",
            Self::_2Cones => "2 cones (points upward)",
            Self::_2Cones2 => "2 cones (points downward)",
            Self::BesomPointUp => "Besom, point up (broom or perch)",
            Self::BesomPointDown => "Besom, point down (broom or perch)",
            Self::Flag => "Flag",
            Self::SphereOverRhombus => "Sphere over rhombus (Circle over rhombus)",
            Self::Square => "Square",
            Self::RectangleHorizontal => "Rectangle, horizontal",
            Self::RectangleVertical => "Rectangle, vertical",
            Self::TrapeziumUp => "Trapezium, up",
            Self::TrapeziumDown => "Trapezium, down",
            Self::TrianglePointUp => "Triangle, point up",
            Self::TrianglePointDown => "Triangle, point down",
            Self::Circle => "Circle",
            Self::TwoUprightCrosses => "Two upright crosses (one over the other)",
            Self::TShape => "T-shape",
            Self::TrianglePointingUpOverACircle => "Triangle pointing up over a circle",
            Self::UprightCrossOverACircle => "Upright cross over a circle",
            Self::RhombusOverACircle => "Rhombus over a circle",
            Self::CircleOverATrianglePointingUp => "Circle over a triangle pointing up",
            Self::OtherShape => "Other shape",
        }
    }
}


impl Marshal for SeamarkTopmark {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for SeamarkTopmark {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::None))
    }
}

impl PduSize for SeamarkTopmark {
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
        let original = SeamarkTopmark::None;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = SeamarkTopmark::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = SeamarkTopmark::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, SeamarkTopmark::None);
    }
}
