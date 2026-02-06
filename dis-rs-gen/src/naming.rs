// Name sanitization: SISO descriptions -> valid Rust identifiers.

use heck::{ToSnakeCase, ToUpperCamelCase};
use std::collections::HashSet;

/// Rust reserved keywords that cannot be used as identifiers.
const RUST_KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn",
    "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in",
    "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while", "yield",
];

/// Convert a sheet title like "Force ID [UID 6]" into a PascalCase type name
/// and a snake_case file name. Returns (type_name, file_name).
pub fn sanitize_type_name(sheet_title: &str) -> (String, String) {
    // Strip " [UID N]" suffix
    let name = if let Some(idx) = sheet_title.find(" [UID") {
        &sheet_title[..idx]
    } else {
        sheet_title
    };

    // Strip "DIS-" prefix
    let name = name.strip_prefix("DIS-").unwrap_or(name);

    // Pre-process for heck
    let name = pre_process_for_heck(name);

    let type_name = name.to_upper_camel_case();
    let file_name = type_name.to_snake_case();

    (type_name, file_name)
}

/// Convert a description string into a valid PascalCase Rust variant name.
pub fn sanitize_variant_name(description: &str) -> String {
    if description.is_empty() {
        return "Unknown".to_string();
    }

    // Check for IEEE version strings like "IEEE 1278.1-2012"
    if let Some(name) = try_ieee_version(description) {
        return name;
    }

    let processed = pre_process_for_heck(description);
    let mut name = processed.to_upper_camel_case();

    // Prefix underscore if starts with digit
    if name.starts_with(|c: char| c.is_ascii_digit()) {
        name.insert(0, '_');
    }

    // Guard against Rust keywords
    if RUST_KEYWORDS.contains(&name.as_str()) {
        name.push('_');
    }

    // Truncate at ~60 chars on word boundary for very long names
    if name.len() > 60 {
        name = truncate_pascal_case(&name, 60);
    }

    if name.is_empty() {
        return "Unknown".to_string();
    }

    name
}

/// Pre-process a description string before passing to heck.
fn pre_process_for_heck(s: &str) -> String {
    let mut result = s.to_string();

    // Strip parenthetical suffixes like " (AFG)" or " (deprecated)"
    // But keep them if that's ALL the content (e.g., "(none)")
    if let Some(idx) = result.rfind('(') {
        let before = result[..idx].trim();
        if !before.is_empty() {
            result = before.to_string();
        }
    }

    // Strip content after " - " for descriptions > 50 chars
    if result.len() > 50 {
        if let Some(idx) = result.find(" - ") {
            let before = result[..idx].trim();
            if !before.is_empty() {
                result = before.to_string();
            }
        }
    }

    // Replace special characters
    result = result.replace('&', " And ");
    result = result.replace('#', " Num ");
    result = result.replace('/', " ");
    result = result.replace('\\', " ");
    result = result.replace('+', " Plus ");
    result = result.replace('>', " Gt ");
    result = result.replace('<', " Lt ");
    result = result.replace('=', " Eq ");
    result = result.replace('@', " At ");
    result = result.replace('%', " Pct ");

    // Remove other non-alphanumeric chars except spaces, hyphens, underscores
    // (heck handles those well)
    result.retain(|c| c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' || c == '.');

    result
}

/// Try to parse IEEE version strings like "IEEE 1278.1-2012" or
/// "IEEE 1278.1A-1998" into a clean identifier.
fn try_ieee_version(s: &str) -> Option<String> {
    let trimmed = s.trim();
    if !trimmed.starts_with("IEEE ") && !trimmed.starts_with("DIS ") {
        return None;
    }

    // Check if this looks like a version: has digits and dots/hyphens
    let rest = trimmed
        .strip_prefix("IEEE ")
        .or_else(|| trimmed.strip_prefix("DIS "))
        .unwrap();

    if !rest.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }

    if !rest.contains('.') && !rest.contains('-') {
        return None;
    }

    // Build identifier: "IEEE 1278.1-2012" -> "Ieee1278_1_2012"
    // "IEEE 1278.1A-1998" -> "Ieee1278_1a1998"
    let prefix = if trimmed.starts_with("IEEE ") {
        "Ieee"
    } else {
        "Dis"
    };

    let mut result = prefix.to_string();
    let mut prev_was_digit = false;
    for c in rest.chars() {
        if c.is_ascii_alphanumeric() {
            if (c == '.' || c == '-') && prev_was_digit {
                result.push('_');
            }
            result.push(c.to_ascii_lowercase());
            prev_was_digit = c.is_ascii_digit();
        } else if c == '.' || c == '-' {
            if prev_was_digit {
                result.push('_');
            }
            prev_was_digit = false;
        } else if c == ' ' {
            prev_was_digit = false;
        }
    }

    Some(result)
}

/// Truncate a PascalCase string at roughly `max_len` on an uppercase boundary.
fn truncate_pascal_case(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        return s.to_string();
    }

    // Find the last uppercase boundary before max_len
    let mut cut = max_len;
    while cut > 0 && !s[cut..].starts_with(|c: char| c.is_ascii_uppercase()) {
        cut -= 1;
    }
    if cut == 0 {
        cut = max_len;
    }

    s[..cut].to_string()
}

/// Deduplicate variant names within an enum. Appends 2, 3, etc. on collision.
/// Uses plain numeric suffix (e.g. Drm2, Reserved3) to maintain PascalCase.
pub fn deduplicate_names(names: &mut [String]) {
    let mut seen = HashSet::new();
    let mut counts = std::collections::HashMap::new();

    // First pass: find duplicates
    for name in names.iter() {
        *counts.entry(name.clone()).or_insert(0u32) += 1;
    }

    // Second pass: rename duplicates
    let mut occurrence = std::collections::HashMap::new();
    for name in names.iter_mut() {
        let count = counts[name.as_str()];
        if count > 1 || seen.contains(name.as_str()) {
            let occ = occurrence.entry(name.clone()).or_insert(0u32);
            *occ += 1;
            if *occ > 1 {
                *name = format!("{}{}", name, occ);
            }
        }
        seen.insert(name.clone());
    }

    // Edge case: the renamed version might also collide
    let mut final_seen = HashSet::new();
    for name in names.iter_mut() {
        let mut candidate = name.clone();
        let mut suffix = 2;
        while final_seen.contains(&candidate) {
            candidate = format!("{}{}", name, suffix);
            suffix += 1;
        }
        final_seen.insert(candidate.clone());
        *name = candidate;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_type_name_basic() {
        let (ty, file) = sanitize_type_name("Force ID [UID 6]");
        assert_eq!(ty, "ForceId");
        assert_eq!(file, "force_id");
    }

    #[test]
    fn test_type_name_with_dis_prefix() {
        let (ty, _) = sanitize_type_name("DIS-PDU Type [UID 4]");
        assert_eq!(ty, "PduType");
    }

    #[test]
    fn test_variant_basic() {
        assert_eq!(sanitize_variant_name("Entity State"), "EntityState");
        assert_eq!(sanitize_variant_name("HE, Shaped Charge"), "HeShapedCharge");
        assert_eq!(sanitize_variant_name("Other"), "Other");
    }

    #[test]
    fn test_variant_strip_parens() {
        assert_eq!(sanitize_variant_name("Afghanistan (AFG)"), "Afghanistan");
    }

    #[test]
    fn test_variant_ieee_version() {
        assert_eq!(
            sanitize_variant_name("IEEE 1278.1-2012"),
            "Ieee1278_1_2012"
        );
        assert_eq!(
            sanitize_variant_name("IEEE 1278.1A-1998"),
            "Ieee1278_1a1998"
        );
    }

    #[test]
    fn test_variant_digit_prefix() {
        let name = sanitize_variant_name("3-Color Camouflage");
        assert!(name.starts_with('_'));
    }

    #[test]
    fn test_variant_slash() {
        assert_eq!(
            sanitize_variant_name("Entity Information/Interaction"),
            "EntityInformationInteraction"
        );
    }

    #[test]
    fn test_dedup() {
        let mut names = vec![
            "Friendly".to_string(),
            "Friendly".to_string(),
            "Friendly".to_string(),
        ];
        deduplicate_names(&mut names);
        assert_eq!(names, vec!["Friendly", "Friendly2", "Friendly3"]);
    }
}
