use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// IsGroupOf-Rest Status [UID 214] (SISO-REF-010 uid 214)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum IsGroupOfRestStatus {
    #[default]
    NotRested = 0,
    HasSleptAnAverageOf1HourPerDayInTheLastThreeDays = 1,
    HasSleptAnAverageOf2HoursPerDayInTheLastThreeDays = 2,
    HasSleptAnAverageOf3HoursPerDayInTheLastThreeDays = 3,
    HasSleptAnAverageOf4HoursPerDayInTheLastThreeDays = 4,
    HasSleptAnAverageOf5HoursPerDayInTheLastThreeDays = 5,
    HasSleptAnAverageOf6HoursPerDayInTheLastThreeDays = 6,
    HasSleptAnAverageOf7HoursPerDayInTheLastThreeDays = 7,
    FullyRested = 8,
}

impl IsGroupOfRestStatus {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::NotRested),
            1 => Some(Self::HasSleptAnAverageOf1HourPerDayInTheLastThreeDays),
            2 => Some(Self::HasSleptAnAverageOf2HoursPerDayInTheLastThreeDays),
            3 => Some(Self::HasSleptAnAverageOf3HoursPerDayInTheLastThreeDays),
            4 => Some(Self::HasSleptAnAverageOf4HoursPerDayInTheLastThreeDays),
            5 => Some(Self::HasSleptAnAverageOf5HoursPerDayInTheLastThreeDays),
            6 => Some(Self::HasSleptAnAverageOf6HoursPerDayInTheLastThreeDays),
            7 => Some(Self::HasSleptAnAverageOf7HoursPerDayInTheLastThreeDays),
            8 => Some(Self::FullyRested),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::NotRested => "Not rested (Has not slept in the last three days)",
            Self::HasSleptAnAverageOf1HourPerDayInTheLastThreeDays => "Has slept an average of 1 hour per day in the last three days.",
            Self::HasSleptAnAverageOf2HoursPerDayInTheLastThreeDays => "Has slept an average of 2 hours per day in the last three days.",
            Self::HasSleptAnAverageOf3HoursPerDayInTheLastThreeDays => "Has slept an average of 3 hours per day in the last three days.",
            Self::HasSleptAnAverageOf4HoursPerDayInTheLastThreeDays => "Has slept an average of 4 hours per day in the last three days.",
            Self::HasSleptAnAverageOf5HoursPerDayInTheLastThreeDays => "Has slept an average of 5 hours per day in the last three days.",
            Self::HasSleptAnAverageOf6HoursPerDayInTheLastThreeDays => "Has slept an average of 6 hours per day in the last three days.",
            Self::HasSleptAnAverageOf7HoursPerDayInTheLastThreeDays => "Has slept an average of 7 hours per day in the last three days.",
            Self::FullyRested => "Fully rested (Has slept an average of 8 hours per day in the last three days)",
        }
    }
}


impl Marshal for IsGroupOfRestStatus {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for IsGroupOfRestStatus {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::NotRested))
    }
}

impl PduSize for IsGroupOfRestStatus {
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
        let original = IsGroupOfRestStatus::NotRested;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = IsGroupOfRestStatus::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = IsGroupOfRestStatus::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, IsGroupOfRestStatus::NotRested);
    }
}
