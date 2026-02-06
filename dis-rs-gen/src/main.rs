mod emitter;
mod model;
mod mod_emitter;
mod naming;
mod xlsx_parser;

use clap::Parser;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "dis-rs-gen")]
#[command(about = "Generate Rust enumerations from SISO-REF-010 xlsx")]
struct Cli {
    /// Path to the SISO-REF-010 xlsx file.
    #[arg(long)]
    xlsx: PathBuf,

    /// Output directory for generated Rust files (e.g. dis-rs/src/enumerations).
    #[arg(long)]
    output_dir: PathBuf,

    /// Print detailed progress information.
    #[arg(long, default_value_t = false)]
    verbose: bool,

    /// Parse and report but do not write any files.
    #[arg(long, default_value_t = false)]
    dry_run: bool,
}

fn main() {
    let cli = Cli::parse();

    eprintln!("dis-rs-gen: reading {}", cli.xlsx.display());

    let mut enums = match xlsx_parser::parse_xlsx(&cli.xlsx, cli.verbose) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("ERROR: {}", e);
            std::process::exit(1);
        }
    };

    // Deduplicate file names: append _uid{N} when two sheets produce the same name
    deduplicate_file_names(&mut enums);

    eprintln!("Parsed {} enumerations from xlsx", enums.len());

    // Count by wire size
    let u8_count = enums
        .iter()
        .filter(|e| e.wire_size == model::WireSize::U8)
        .count();
    let u16_count = enums
        .iter()
        .filter(|e| e.wire_size == model::WireSize::U16)
        .count();
    let u32_count = enums
        .iter()
        .filter(|e| e.wire_size == model::WireSize::U32)
        .count();
    eprintln!(
        "  {} u8 enums, {} u16 newtypes, {} u32 newtypes",
        u8_count, u16_count, u32_count
    );

    if cli.dry_run {
        eprintln!("Dry run -- no files written.");
        // Print summary of what would be generated
        for def in &enums {
            println!(
                "  {}.rs  ({} entries, {:?}, uid={})",
                def.rust_file_name,
                def.entries.len(),
                def.wire_size,
                def.uid
            );
        }
        return;
    }

    // Ensure output directory exists
    if let Err(e) = fs::create_dir_all(&cli.output_dir) {
        eprintln!("ERROR: cannot create output dir: {}", e);
        std::process::exit(1);
    }

    // Generate each enum file
    let mut written = 0u32;
    for def in &enums {
        let code = emitter::emit_enum(def);
        let path = cli.output_dir.join(format!("{}.rs", def.rust_file_name));
        if let Err(e) = fs::write(&path, &code) {
            eprintln!("ERROR writing {}: {}", path.display(), e);
            std::process::exit(1);
        }
        written += 1;
        if cli.verbose {
            eprintln!("  wrote {}", path.display());
        }
    }

    // Generate mod.rs
    let mod_code = mod_emitter::emit_mod_rs(&enums);
    let mod_path = cli.output_dir.join("mod.rs");
    if let Err(e) = fs::write(&mod_path, &mod_code) {
        eprintln!("ERROR writing {}: {}", mod_path.display(), e);
        std::process::exit(1);
    }

    eprintln!(
        "Done: wrote {} enum files + mod.rs to {}",
        written,
        cli.output_dir.display()
    );
}

/// When two enums produce the same file name (e.g. two sheets both named
/// "TCAS/ACAS Type"), append _uid{N} to disambiguate both the file name
/// and the type name.
fn deduplicate_file_names(enums: &mut [model::EnumDef]) {
    // Count occurrences of each file name
    let mut counts: HashMap<String, u32> = HashMap::new();
    for e in enums.iter() {
        *counts.entry(e.rust_file_name.clone()).or_insert(0) += 1;
    }

    // For any name with count > 1, append _uid{N}
    for e in enums.iter_mut() {
        if counts[&e.rust_file_name] > 1 {
            e.rust_file_name = format!("{}_uid{}", e.rust_file_name, e.uid);
            e.rust_type_name = format!("{}Uid{}", e.rust_type_name, e.uid);
        }
    }
}
