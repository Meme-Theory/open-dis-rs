use thiserror::Error;

#[derive(Debug, Error)]
pub enum DisError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("unknown PDU type: {0}")]
    UnknownPduType(u8),

    #[error("invalid enum value {value} for {enum_name}")]
    InvalidEnumValue {
        enum_name: &'static str,
        value: u32,
    },

    #[error("PDU too short: expected {expected} bytes, got {actual}")]
    PduTooShort { expected: usize, actual: usize },

    #[error("PDU length mismatch: header says {header_length}, marshalled {actual_length}")]
    LengthMismatch {
        header_length: usize,
        actual_length: usize,
    },
}
