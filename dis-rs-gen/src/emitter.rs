// Emit Rust source code from EnumDef.
//
// Two patterns:
//   Pattern A: #[repr(u8)] enum -- for u8 enums (max value <= 255)
//   Pattern B: newtype struct -- for u16/u32 enums (sparse values)

use crate::model::{EnumDef, WireSize};

/// Generate a complete Rust source file for one enumeration.
pub fn emit_enum(def: &EnumDef) -> String {
    match def.wire_size {
        WireSize::U8 => emit_repr_enum(def),
        WireSize::U16 | WireSize::U32 => emit_newtype_enum(def),
    }
}

/// Pattern A: #[repr(u8)] enum with from_u8/as_u8 + Marshal/Unmarshal/PduSize.
fn emit_repr_enum(def: &EnumDef) -> String {
    let ty = &def.rust_type_name;
    let mut out = String::with_capacity(4096);

    // Imports
    out.push_str("use crate::codec::{Marshal, PduSize, Unmarshal};\n");
    out.push_str("use std::io::{self, Read, Write};\n");
    out.push('\n');

    // Doc comment
    out.push_str(&format!(
        "/// {} (SISO-REF-010 uid {})\n",
        escape_doc(&def.name),
        def.uid
    ));

    // Derives + repr
    out.push_str("#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]\n");
    out.push_str("#[repr(u8)]\n");
    out.push_str(&format!("pub enum {} {{\n", ty));

    // Variants
    for (i, entry) in def.entries.iter().enumerate() {
        if i == 0 {
            out.push_str("    #[default]\n");
        }
        out.push_str(&format!("    {} = {},\n", entry.rust_name, entry.value));
    }
    out.push_str("}\n\n");

    // impl block: from_u8, as_u8, description
    out.push_str(&format!("impl {} {{\n", ty));

    // from_u8
    out.push_str("    pub fn from_u8(value: u8) -> Option<Self> {\n");
    out.push_str("        match value {\n");
    for entry in &def.entries {
        out.push_str(&format!(
            "            {} => Some(Self::{}),\n",
            entry.value, entry.rust_name
        ));
    }
    out.push_str("            _ => None,\n");
    out.push_str("        }\n");
    out.push_str("    }\n\n");

    // as_u8
    out.push_str("    pub fn as_u8(self) -> u8 {\n");
    out.push_str("        self as u8\n");
    out.push_str("    }\n\n");

    // description
    out.push_str("    pub fn description(self) -> &'static str {\n");
    out.push_str("        match self {\n");
    for entry in &def.entries {
        out.push_str(&format!(
            "            Self::{} => \"{}\",\n",
            entry.rust_name,
            escape_str(&entry.description)
        ));
    }
    out.push_str("        }\n");
    out.push_str("    }\n");
    out.push_str("}\n\n");

    // Default variant name for unwrap_or in Unmarshal
    let default_variant = &def.entries[0].rust_name;

    // Marshal
    out.push('\n');
    out.push_str(&format!("impl Marshal for {} {{\n", ty));
    out.push_str("    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {\n");
    out.push_str("        w.write_all(&[self.as_u8()])\n");
    out.push_str("    }\n");
    out.push_str("}\n\n");

    // Unmarshal
    out.push_str(&format!("impl Unmarshal for {} {{\n", ty));
    out.push_str("    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {\n");
    out.push_str("        let mut buf = [0u8; 1];\n");
    out.push_str("        r.read_exact(&mut buf)?;\n");
    out.push_str(&format!(
        "        Ok(Self::from_u8(buf[0]).unwrap_or(Self::{}))\n",
        default_variant
    ));
    out.push_str("    }\n");
    out.push_str("}\n\n");

    // PduSize
    out.push_str(&format!("impl PduSize for {} {{\n", ty));
    out.push_str("    fn marshalled_size(&self) -> usize {\n");
    out.push_str("        1\n");
    out.push_str("    }\n");
    out.push_str("}\n\n");

    // Tests
    out.push_str("#[cfg(test)]\n");
    out.push_str("mod tests {\n");
    out.push_str("    use super::*;\n");
    out.push_str("    use std::io::Cursor;\n\n");

    out.push_str("    #[test]\n");
    out.push_str("    fn round_trip() {\n");
    // Test first entry
    let first = &def.entries[0];
    out.push_str(&format!(
        "        let original = {}::{};\n",
        ty, first.rust_name
    ));
    out.push_str("        let mut buf = Vec::new();\n");
    out.push_str("        original.marshal(&mut buf).unwrap();\n");
    out.push_str(&format!("        assert_eq!(buf, [{}]);\n", first.value));
    out.push_str(&format!(
        "        let decoded = {}::unmarshal(&mut Cursor::new(&buf)).unwrap();\n",
        ty
    ));
    out.push_str("        assert_eq!(original, decoded);\n");
    out.push_str("    }\n\n");

    // Find an unused u8 value for the unknown-defaults test
    let used_values: std::collections::HashSet<u64> =
        def.entries.iter().map(|e| e.value).collect();
    let unknown_val = (0..=255u64)
        .rev()
        .find(|v| !used_values.contains(v))
        .unwrap_or(254);

    out.push_str("    #[test]\n");
    out.push_str("    fn unknown_defaults() {\n");
    out.push_str(&format!(
        "        let mut buf = Cursor::new(&[{}u8]);\n",
        unknown_val
    ));
    out.push_str(&format!(
        "        let decoded = {}::unmarshal(&mut buf).unwrap();\n",
        ty
    ));
    out.push_str(&format!(
        "        assert_eq!(decoded, {}::{});\n",
        ty, default_variant
    ));
    out.push_str("    }\n");
    out.push_str("}\n");

    out
}

/// Pattern B: newtype struct with pub const entries + Marshal/Unmarshal/PduSize.
fn emit_newtype_enum(def: &EnumDef) -> String {
    let ty = &def.rust_type_name;
    let wire_type = def.wire_size.rust_type();
    let byte_count = def.wire_size.byte_count();
    let mut out = String::with_capacity(4096);

    // Imports
    out.push_str("use crate::codec::{Marshal, PduSize, Unmarshal};\n");
    out.push_str("use std::io::{self, Read, Write};\n");
    out.push('\n');

    // Doc comment
    out.push_str(&format!(
        "/// {} (SISO-REF-010 uid {})\n",
        escape_doc(&def.name),
        def.uid
    ));

    // Struct
    out.push_str("#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]\n");
    out.push_str(&format!("pub struct {}(pub {});\n\n", ty, wire_type));

    // Constants
    out.push_str("#[allow(non_upper_case_globals)]\n");
    out.push_str(&format!("impl {} {{\n", ty));
    for entry in &def.entries {
        out.push_str(&format!(
            "    pub const {}: Self = Self({});\n",
            entry.rust_name, entry.value
        ));
    }
    out.push('\n');

    // description method
    out.push_str("    pub fn description(self) -> &'static str {\n");
    out.push_str("        match self.0 {\n");
    for entry in &def.entries {
        out.push_str(&format!(
            "            {} => \"{}\",\n",
            entry.value,
            escape_str(&entry.description)
        ));
    }
    out.push_str("            _ => \"Unknown\",\n");
    out.push_str("        }\n");
    out.push_str("    }\n");
    out.push_str("}\n\n");

    // Marshal
    out.push_str(&format!("impl Marshal for {} {{\n", ty));
    out.push_str("    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {\n");
    out.push_str("        w.write_all(&self.0.to_be_bytes())\n");
    out.push_str("    }\n");
    out.push_str("}\n\n");

    // Unmarshal
    out.push_str(&format!("impl Unmarshal for {} {{\n", ty));
    out.push_str("    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {\n");
    out.push_str(&format!(
        "        let mut buf = [0u8; {}];\n",
        byte_count
    ));
    out.push_str("        r.read_exact(&mut buf)?;\n");
    out.push_str(&format!(
        "        Ok(Self({}::from_be_bytes(buf)))\n",
        wire_type
    ));
    out.push_str("    }\n");
    out.push_str("}\n\n");

    // PduSize
    out.push_str(&format!("impl PduSize for {} {{\n", ty));
    out.push_str("    fn marshalled_size(&self) -> usize {\n");
    out.push_str(&format!("        {}\n", byte_count));
    out.push_str("    }\n");
    out.push_str("}\n\n");

    // Tests
    out.push_str("#[cfg(test)]\n");
    out.push_str("mod tests {\n");
    out.push_str("    use super::*;\n");
    out.push_str("    use std::io::Cursor;\n\n");

    out.push_str("    #[test]\n");
    out.push_str("    fn round_trip() {\n");
    // Use first entry for test
    let first = &def.entries[0];
    out.push_str(&format!(
        "        let original = {}::{};\n",
        ty, first.rust_name
    ));
    out.push_str("        let mut buf = Vec::new();\n");
    out.push_str("        original.marshal(&mut buf).unwrap();\n");
    out.push_str(&format!(
        "        assert_eq!(buf.len(), {});\n",
        byte_count
    ));
    out.push_str(&format!(
        "        let decoded = {}::unmarshal(&mut Cursor::new(&buf)).unwrap();\n",
        ty
    ));
    out.push_str("        assert_eq!(original, decoded);\n");
    out.push_str("    }\n\n");

    out.push_str("    #[test]\n");
    out.push_str("    fn unknown_value_preserved() {\n");
    // Use a value that's unlikely to be a valid entry
    let unknown_val = match def.wire_size {
        WireSize::U16 => "9999",
        WireSize::U32 => "999999",
        WireSize::U8 => unreachable!(),
    };
    out.push_str(&format!(
        "        let original = {}({});\n",
        ty, unknown_val
    ));
    out.push_str("        let mut buf = Vec::new();\n");
    out.push_str("        original.marshal(&mut buf).unwrap();\n");
    out.push_str(&format!(
        "        let decoded = {}::unmarshal(&mut Cursor::new(&buf)).unwrap();\n",
        ty
    ));
    out.push_str("        assert_eq!(original, decoded);\n");
    out.push_str("        assert_eq!(decoded.description(), \"Unknown\");\n");
    out.push_str("    }\n");
    out.push_str("}\n");

    out
}

/// Escape a string for use in a Rust doc comment (replace backslashes).
fn escape_doc(s: &str) -> String {
    s.replace('\\', "\\\\")
}

/// Escape a string for use inside a Rust string literal.
fn escape_str(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
