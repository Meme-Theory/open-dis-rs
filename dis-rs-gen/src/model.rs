// Data model for parsed SISO enumerations.

/// Wire size derived from the maximum value in an enumeration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireSize {
    U8,
    U16,
    U32,
}

impl WireSize {
    pub fn from_max_value(max: u64) -> Self {
        if max <= 255 {
            WireSize::U8
        } else if max <= 65535 {
            WireSize::U16
        } else {
            WireSize::U32
        }
    }

    pub fn byte_count(self) -> usize {
        match self {
            WireSize::U8 => 1,
            WireSize::U16 => 2,
            WireSize::U32 => 4,
        }
    }

    pub fn rust_type(self) -> &'static str {
        match self {
            WireSize::U8 => "u8",
            WireSize::U16 => "u16",
            WireSize::U32 => "u32",
        }
    }
}

/// A single entry (variant or const) in an enumeration.
#[derive(Debug, Clone)]
pub struct EnumEntry {
    /// Numeric value from the xlsx.
    pub value: u64,
    /// Raw description from xlsx (e.g. "High Explosive (HE)").
    pub description: String,
    /// Sanitized PascalCase Rust identifier (e.g. "HighExplosive").
    pub rust_name: String,
}

/// A complete enumeration definition parsed from one xlsx sheet.
#[derive(Debug, Clone)]
pub struct EnumDef {
    /// SISO UID from the sheet title.
    pub uid: u32,
    /// Original name from the sheet title (e.g. "Force ID").
    pub name: String,
    /// Sanitized PascalCase type name (e.g. "ForceId").
    pub rust_type_name: String,
    /// Snake_case module file name (e.g. "force_id").
    pub rust_file_name: String,
    /// All entries (variants or consts), in value order.
    pub entries: Vec<EnumEntry>,
    /// Wire size computed from max value.
    pub wire_size: WireSize,
}
