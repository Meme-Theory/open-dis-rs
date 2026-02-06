// Generate mod.rs with sorted mod declarations and pub use re-exports.

use crate::model::EnumDef;

/// Generate the contents of enumerations/mod.rs.
pub fn emit_mod_rs(enums: &[EnumDef]) -> String {
    // Collect and sort by file name
    let mut items: Vec<(&str, &str)> = enums
        .iter()
        .map(|e| (e.rust_file_name.as_str(), e.rust_type_name.as_str()))
        .collect();
    items.sort_by_key(|(file, _)| *file);

    let mut out = String::with_capacity(items.len() * 80);

    // mod declarations
    for (file, _) in &items {
        out.push_str(&format!("mod {};\n", file));
    }

    out.push('\n');

    // pub use re-exports
    for (file, ty) in &items {
        out.push_str(&format!("pub use {}::{};\n", file, ty));
    }

    out
}
