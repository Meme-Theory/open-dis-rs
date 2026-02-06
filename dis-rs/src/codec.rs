use std::io::{self, Read, Write};

/// Serialize this type to a DIS wire-format byte stream (big-endian).
pub trait Marshal {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()>;
}

/// Deserialize this type from a DIS wire-format byte stream (big-endian).
pub trait Unmarshal: Sized {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self>;
}

/// Return the exact byte count this type occupies on the wire.
pub trait PduSize {
    fn marshalled_size(&self) -> usize;
}
