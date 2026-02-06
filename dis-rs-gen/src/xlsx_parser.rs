// Parse SISO-REF-010 v36 xlsx into Vec<EnumDef>.

use calamine::{open_workbook, Data, Range, Reader, Xlsx};
use std::path::Path;

use crate::model::{EnumDef, EnumEntry, WireSize};
use crate::naming::{deduplicate_names, sanitize_type_name, sanitize_variant_name};

/// UID-based name overrides for backward compatibility with hand-written code.
/// Format: (uid, type_name, file_name)
const NAME_OVERRIDES: &[(u32, &str, &str)] = &[
    (60, "WarheadType", "warhead_type"),
    (61, "FuseType", "fuse_type"),
];

/// Parse all enumeration sheets from the xlsx file.
pub fn parse_xlsx(path: &Path, verbose: bool) -> Result<Vec<EnumDef>, String> {
    let mut workbook: Xlsx<_> = open_workbook(path)
        .map_err(|e| format!("Failed to open xlsx: {}", e))?;

    let sheet_names: Vec<String> = workbook.sheet_names().to_vec();
    let mut enums = Vec::new();
    let mut skipped_bitfield = 0u32;
    let mut skipped_other = 0u32;

    for sheet_name in &sheet_names {
        let range = match workbook.worksheet_range(sheet_name) {
            Ok(r) => r,
            Err(_) => {
                skipped_other += 1;
                continue;
            }
        };

        match classify_and_parse_sheet(sheet_name, &range, verbose) {
            SheetResult::Enum(def) => {
                enums.push(def);
            }
            SheetResult::Bitfield => {
                skipped_bitfield += 1;
                if verbose {
                    eprintln!("  SKIP bitfield: {}", sheet_name);
                }
            }
            SheetResult::Skip(reason) => {
                skipped_other += 1;
                if verbose {
                    eprintln!("  SKIP {}: {}", reason, sheet_name);
                }
            }
        }
    }

    // Sort by UID for deterministic output
    enums.sort_by_key(|e| e.uid);

    if verbose {
        eprintln!(
            "Parsed {} enumerations, skipped {} bitfields, {} other",
            enums.len(),
            skipped_bitfield,
            skipped_other
        );
    }

    Ok(enums)
}

enum SheetResult {
    Enum(EnumDef),
    Bitfield,
    Skip(&'static str),
}

fn classify_and_parse_sheet(
    sheet_name: &str,
    range: &Range<Data>,
    verbose: bool,
) -> SheetResult {
    let rows: Vec<Vec<Data>> = range.rows().map(|r| r.to_vec()).collect();

    if rows.len() < 3 {
        return SheetResult::Skip("too few rows");
    }

    // Row 0 is the title row (merged), row 1 is headers, row 2+ is data
    // But some sheets have the headers in row 0 directly.
    // Detect header row by looking for "Value" or "Value1" in row 0 or row 1.
    let (header_row_idx, title_text) = find_header_and_title(&rows, sheet_name);

    if header_row_idx >= rows.len() {
        return SheetResult::Skip("no header row");
    }

    let headers: Vec<String> = rows[header_row_idx]
        .iter()
        .map(|c| cell_to_string(c).trim().to_string())
        .collect();

    // Classify: bitfield sheets have "Position" and "Length" columns
    if headers.iter().any(|h| h == "Position")
        && headers.iter().any(|h| h == "Length")
    {
        return SheetResult::Bitfield;
    }

    // Enum sheets need at least a value column and a description column
    let value_col = headers
        .iter()
        .position(|h| h == "Value" || h == "Value1");
    let desc_col = headers
        .iter()
        .position(|h| h == "Description" || h == "Meaning");

    let value_col = match value_col {
        Some(c) => c,
        None => return SheetResult::Skip("no Value column"),
    };
    let desc_col = match desc_col {
        Some(c) => c,
        None => return SheetResult::Skip("no Description column"),
    };

    // Check for Value2 column (range end)
    let value2_col = headers.iter().position(|h| h == "Value2");

    // Extract UID from title
    let uid = extract_uid(&title_text).unwrap_or(0);

    // Parse entries
    let mut entries = Vec::new();
    let mut max_value: u64 = 0;

    for row in &rows[(header_row_idx + 1)..] {
        let val_cell = row.get(value_col);
        let desc_cell = row.get(desc_col);

        let value = match val_cell.and_then(cell_to_u64) {
            Some(v) => v,
            None => continue, // Skip rows without numeric value
        };

        let value2 = value2_col
            .and_then(|col| row.get(col))
            .and_then(cell_to_u64);

        let is_range = match value2 {
            Some(v2) => v2 != value,
            None => false,
        };

        // Skip range entries (they represent reserved/unassigned ranges)
        if is_range {
            // Still track max for wire size
            if let Some(v2) = value2 {
                if v2 > max_value {
                    max_value = v2;
                }
            }
            continue;
        }

        let description = desc_cell
            .map(cell_to_string)
            .unwrap_or_default()
            .trim()
            .to_string();

        if description.is_empty() {
            continue;
        }

        if value > max_value {
            max_value = value;
        }

        let rust_name = sanitize_variant_name(&description);

        entries.push(EnumEntry {
            value,
            description,
            rust_name,
        });
    }

    if entries.is_empty() {
        return SheetResult::Skip("no entries");
    }

    // Deduplicate variant names
    let mut names: Vec<String> = entries.iter().map(|e| e.rust_name.clone()).collect();
    deduplicate_names(&mut names);
    for (entry, name) in entries.iter_mut().zip(names.into_iter()) {
        entry.rust_name = name;
    }

    // Sort entries by value
    entries.sort_by_key(|e| e.value);

    let wire_size = WireSize::from_max_value(max_value);
    let (mut rust_type_name, mut rust_file_name) = sanitize_type_name(&title_text);

    // Apply UID-based name overrides for backward compatibility
    for &(override_uid, override_type, override_file) in NAME_OVERRIDES {
        if uid == override_uid {
            rust_type_name = override_type.to_string();
            rust_file_name = override_file.to_string();
            break;
        }
    }

    if verbose {
        eprintln!(
            "  ENUM uid={} {} ({} entries, {:?})",
            uid,
            rust_type_name,
            entries.len(),
            wire_size
        );
    }

    SheetResult::Enum(EnumDef {
        uid,
        name: title_text,
        rust_type_name,
        rust_file_name,
        entries,
        wire_size,
    })
}

/// Find the header row index and the title text.
/// Returns (header_row_index, title_text).
fn find_header_and_title(rows: &[Vec<Data>], sheet_name: &str) -> (usize, String) {
    // Check if row 0 looks like headers
    let row0_str: Vec<String> = rows[0]
        .iter()
        .map(|c| cell_to_string(c).trim().to_string())
        .collect();

    if row0_str.iter().any(|h| h == "Value" || h == "Value1") {
        // Row 0 is headers; title comes from sheet name
        return (0, sheet_name.to_string());
    }

    // Row 0 is title, row 1 should be headers
    let title = row0_str
        .iter()
        .find(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| sheet_name.to_string());

    if rows.len() > 1 {
        let row1_str: Vec<String> = rows[1]
            .iter()
            .map(|c| cell_to_string(c).trim().to_string())
            .collect();
        if row1_str.iter().any(|h| h == "Value" || h == "Value1") {
            return (1, title);
        }
    }

    // Try row 2
    if rows.len() > 2 {
        let row2_str: Vec<String> = rows[2]
            .iter()
            .map(|c| cell_to_string(c).trim().to_string())
            .collect();
        if row2_str.iter().any(|h| h == "Value" || h == "Value1") {
            return (2, title);
        }
    }

    // Fallback: assume row 1
    (1, title)
}

/// Extract UID number from title like "Force ID [UID 6]".
fn extract_uid(title: &str) -> Option<u32> {
    if let Some(start) = title.find("[UID ") {
        let rest = &title[(start + 5)..];
        let end = rest.find(']').unwrap_or(rest.len());
        rest[..end].trim().parse().ok()
    } else {
        None
    }
}

/// Convert a calamine cell to a string.
fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::String(s) => s.clone(),
        Data::Int(i) => i.to_string(),
        Data::Float(f) => {
            // If it's a whole number, format without decimal
            if *f == (*f as i64) as f64 {
                (*f as i64).to_string()
            } else {
                f.to_string()
            }
        }
        Data::Bool(b) => b.to_string(),
        Data::Empty => String::new(),
        _ => format!("{}", cell),
    }
}

/// Try to convert a calamine cell to u64.
fn cell_to_u64(cell: &Data) -> Option<u64> {
    match cell {
        Data::Int(i) => {
            if *i >= 0 {
                Some(*i as u64)
            } else {
                None
            }
        }
        Data::Float(f) => {
            if *f >= 0.0 && *f == (*f as u64) as f64 {
                Some(*f as u64)
            } else {
                None
            }
        }
        Data::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}
