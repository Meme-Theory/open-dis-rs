use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Attached Parts [UID 57] (SISO-REF-010 uid 57)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttachedParts(pub u16);

#[allow(non_upper_case_globals)]
impl AttachedParts {
    pub const NothingEmpty: Self = Self(0);
    pub const M16a42Rifle: Self = Self(896);
    pub const M249Saw: Self = Self(897);
    pub const M60MachineGun: Self = Self(898);
    pub const M203GrenadeLauncher: Self = Self(899);
    pub const M136At4: Self = Self(900);
    pub const M47Dragon: Self = Self(901);
    pub const AawsMJavelin: Self = Self(902);
    pub const M18a1ClaymoreMine: Self = Self(903);
    pub const Mk19GrenadeLauncher: Self = Self(904);
    pub const M2MachineGun: Self = Self(905);

    pub fn description(self) -> &'static str {
        match self.0 {
            0 => "Nothing, Empty",
            896 => "M16A42 rifle",
            897 => "M249 SAW",
            898 => "M60 Machine gun",
            899 => "M203 Grenade Launcher",
            900 => "M136 AT4",
            901 => "M47 Dragon",
            902 => "AAWS-M Javelin",
            903 => "M18A1 Claymore Mine",
            904 => "MK19 Grenade Launcher",
            905 => "M2 Machine Gun",
            _ => "Unknown",
        }
    }
}

impl Marshal for AttachedParts {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.0.to_be_bytes())
    }
}

impl Unmarshal for AttachedParts {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 2];
        r.read_exact(&mut buf)?;
        Ok(Self(u16::from_be_bytes(buf)))
    }
}

impl PduSize for AttachedParts {
    fn marshalled_size(&self) -> usize {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = AttachedParts::NothingEmpty;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 2);
        let decoded = AttachedParts::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_value_preserved() {
        let original = AttachedParts(9999);
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        let decoded = AttachedParts::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
        assert_eq!(decoded.description(), "Unknown");
    }
}
