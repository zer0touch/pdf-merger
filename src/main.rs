//! PDF Merger - A modern GUI and CLI application for merging PDF files
//!
//! This application provides both a graphical user interface using Slint
//! and a command-line interface for merging PDF files.

mod cli;
mod db;
mod gui;
mod pdf;

use anyhow::{Context, Result};
use clap::Parser;
use std::path::PathBuf;
use tracing::{error, info};

/// PDF Merger - Merge multiple PDF files into one
#[derive(Parser)]
#[command(name = "pdf-merger")]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// Run in GUI mode (default if no other command specified)
    #[arg(short, long)]
    gui: bool,

    /// Path to the SQLite database file for history
    #[arg(short, long, default_value = "pdf_merger_history.db")]
    db_path: PathBuf,

    /// Enable verbose logging
    #[arg(short, long)]
    verbose: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(clap::Subcommand)]
enum Commands {
    /// Merge multiple PDF files into one (CLI mode)
    Merge {
        /// Input PDF files to merge (can specify multiple)
        #[arg(required = true)]
        input: Vec<PathBuf>,

        /// Output file path (default: merged_<timestamp>.pdf)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Don't save to history database
        #[arg(long)]
        no_history: bool,
    },

    /// View merge history
    History {
        /// Number of recent merges to show (default: 10)
        #[arg(short, long, default_value = "10")]
        limit: usize,

        /// Show all details including input files
        #[arg(short, long)]
        detailed: bool,

        /// Output as JSON format
        #[arg(short, long)]
        json: bool,
    },

    /// Clear all merge history
    Clear {
        /// Don't prompt for confirmation
        #[arg(short, long)]
        force: bool,
    },

    /// Show statistics about merge history
    Stats {
        /// Output as JSON format
        #[arg(short, long)]
        json: bool,
    },

    /// Validate PDF files without merging
    Validate {
        /// PDF files to validate
        #[arg(required = true)]
        files: Vec<PathBuf>,
    },

    /// Show information about a PDF file
    Info {
        /// PDF file to inspect
        #[arg(required = true)]
        file: PathBuf,
    },

    /// Launch the graphical user interface
    Gui {
        /// Path to the SQLite database file for history
        #[arg(short, long)]
        db_path: Option<PathBuf>,
    },
}

fn main() -> Result<()> {
    // Parse command line arguments
    let cli = Cli::parse();

    // Set up logging
    setup_logging(cli.verbose);

    info!("PDF Merger starting...");

    // Determine mode: GUI or CLI
    let result = if cli.gui || cli.command.is_none() {
        // Run GUI mode by default or when --gui is specified
        info!("Using database path: {}", cli.db_path.display());
        run_gui_mode(&cli.db_path)
    } else {
        // Run CLI mode with specific command
        run_cli_mode(cli)
    };

    if let Err(e) = &result {
        error!("Application error: {}", e);
    }

    result
}

/// Set up logging based on verbosity level
fn setup_logging(verbose: bool) {
    let filter = if verbose {
        "debug,pdf_merger=trace"
    } else {
        "info,pdf_merger=warn"
    };

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        .init();
}

/// Run the application in GUI mode
fn run_gui_mode(db_path: &PathBuf) -> Result<()> {
    info!("Starting GUI mode");

    // Initialize the database to ensure it exists
    match db::PdfMergerDb::new(db_path) {
        Ok(_db) => info!(
            "Database initialized successfully at: {}",
            db_path.display()
        ),
        Err(e) => {
            error!(
                "Failed to initialize database at {}: {}",
                db_path.display(),
                e
            );
            return Err(anyhow::anyhow!(
                "Failed to initialize database at {}: {}",
                db_path.display(),
                e
            ));
        }
    }

    // Create and run the GUI
    let gui = gui::PdfMergerGui::new().context("Failed to create GUI")?;

    info!("GUI initialized successfully");

    // Run the event loop
    gui.run().context("GUI event loop failed")?;

    info!("GUI exited");
    Ok(())
}

/// Run the application in CLI mode
fn run_cli_mode(cli: Cli) -> Result<()> {
    // Create a CLI-specific command structure
    let cli_commands = match cli.command {
        Some(cmd) => cmd,
        None => return Ok(()), // Should not happen due to earlier check
    };

    match cli_commands {
        Commands::Merge {
            input,
            output,
            no_history,
        } => {
            info!("Merging {} PDF files", input.len());

            let result = merge_pdfs(&input, output.as_ref(), no_history, &cli.db_path)?;

            if !no_history {
                save_to_history(&cli.db_path, &input, &result.output_path, result.file_size)?;
            }

            println!("✓ Successfully merged {} files", input.len());
            println!("  Output: {}", result.output_path.display());
            println!("  Size: {} bytes", format_bytes(result.file_size));

            Ok(())
        }
        Commands::History {
            limit,
            detailed,
            json,
        } => {
            info!("Showing merge history (limit: {})", limit);
            show_history(&cli.db_path, limit, detailed, json)
        }
        Commands::Clear { force } => {
            info!("Clearing merge history");
            clear_history(&cli.db_path, force)
        }
        Commands::Stats { json } => {
            info!("Showing merge statistics");
            show_stats(&cli.db_path, json)
        }
        Commands::Validate { files } => {
            info!("Validating {} PDF files", files.len());
            validate_files(&files)
        }
        Commands::Info { file } => {
            info!("Showing info for: {}", file.display());
            show_file_info(&file)
        }
        Commands::Gui { db_path: custom_db } => {
            // Explicit GUI command - use custom path if provided
            let db = custom_db.unwrap_or_else(|| cli.db_path.clone());
            run_gui_mode(&db)
        }
    }
}

/// Result of a merge operation
struct MergeResult {
    output_path: PathBuf,
    file_size: u64,
}

/// Merge multiple PDF files
fn merge_pdfs(
    input_files: &[PathBuf],
    output_path: Option<&PathBuf>,
    _no_history: bool,
    _db_path: &PathBuf,
) -> Result<MergeResult> {
    if input_files.is_empty() {
        anyhow::bail!("No input files provided");
    }

    info!("Starting merge operation with {} files", input_files.len());

    let mut merger = pdf::PdfMerger::new();

    for (i, path) in input_files.iter().enumerate() {
        info!("Adding file {}: {}", i + 1, path.display());

        merger
            .add_file(path)
            .with_context(|| format!("Failed to add file: {}", path.display()))?;
    }

    let output = output_path
        .map(|p| p.clone())
        .unwrap_or_else(|| PathBuf::from(pdf::generate_output_name(merger.get_files())));

    info!("Merging to: {}", output.display());

    let file_size = merger.merge(&output).context("Failed to merge PDF files")?;

    info!("Merge complete. Output size: {} bytes", file_size);

    Ok(MergeResult {
        output_path: output,
        file_size,
    })
}

/// Save merge operation to history database
fn save_to_history(
    db_path: &PathBuf,
    input_files: &[PathBuf],
    output_path: &PathBuf,
    file_size: u64,
) -> Result<()> {
    let db = db::PdfMergerDb::new(db_path).context("Failed to open database")?;

    let input_paths: Vec<String> = input_files
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect();

    db.insert_merge(
        output_path.to_string_lossy().to_string(),
        input_paths,
        file_size,
    )
    .context("Failed to save merge history")?;

    info!("Merge saved to history");
    Ok(())
}

/// Display merge history
fn show_history(db_path: &PathBuf, limit: usize, detailed: bool, json: bool) -> Result<()> {
    let db = db::PdfMergerDb::new(db_path).context("Failed to open database")?;

    let records = db
        .get_recent_merges(limit)
        .context("Failed to retrieve merge history")?;

    if records.is_empty() {
        println!("No merge history found.");
        return Ok(());
    }

    if json {
        let output =
            serde_json::to_string_pretty(&records).context("Failed to serialize history")?;
        println!("{}", output);
    } else {
        println!("Merge History ({} records):", records.len());
        println!("{}", "=".repeat(80));

        for record in records {
            let date = record.created_at.format("%Y-%m-%d %H:%M:%S");
            println!(
                "\n[{}] {} - {}",
                record.id,
                date,
                format_bytes(record.file_size_bytes)
            );
            println!("  Output: {}", record.output_path);

            if detailed {
                println!("  Input files ({}):", record.input_files.len());
                for file in &record.input_files {
                    println!("    - {}", file);
                }
            } else {
                println!("  Input files: {} files", record.input_files.len());
            }
        }
    }

    Ok(())
}

/// Clear merge history
fn clear_history(db_path: &PathBuf, force: bool) -> Result<()> {
    let db = db::PdfMergerDb::new(db_path).context("Failed to open database")?;

    let count = db
        .get_total_count()
        .context("Failed to get history count")?;

    if count == 0 {
        println!("History is already empty.");
        return Ok(());
    }

    if !force {
        print!(
            "Are you sure you want to clear all {} merge records? [y/N] ",
            count
        );
        std::io::Write::flush(&mut std::io::stdout())?;

        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;

        if !input.trim().eq_ignore_ascii_case("y") {
            println!("Cancelled.");
            return Ok(());
        }
    }

    let deleted = db.clear_history().context("Failed to clear history")?;

    println!("✓ Cleared {} merge records.", deleted);

    Ok(())
}

/// Show statistics about merge history
fn show_stats(db_path: &PathBuf, json: bool) -> Result<()> {
    let db = db::PdfMergerDb::new(db_path).context("Failed to open database")?;

    let (count, total_size) = db.get_statistics().context("Failed to get statistics")?;

    if json {
        let stats = serde_json::json!({
            "total_merges": count,
            "total_size_bytes": total_size,
            "total_size_human": format_bytes(total_size),
        });
        println!("{}", serde_json::to_string_pretty(&stats)?);
    } else {
        println!("Merge Statistics:");
        println!("{}", "=".repeat(40));
        println!("Total merges: {}", count);
        println!("Total size: {}", format_bytes(total_size));

        if count > 0 {
            let avg = total_size / (count as u64);
            println!("Average size: {}", format_bytes(avg));
        }
    }

    Ok(())
}

/// Validate PDF files
fn validate_files(files: &[PathBuf]) -> Result<()> {
    let mut valid_count = 0;
    let mut invalid_count = 0;

    println!("Validating {} PDF files...", files.len());
    println!("{}", "=".repeat(60));

    for path in files {
        let pdf = pdf::PdfFile::new(path);

        match pdf.validate() {
            Ok(_) => {
                let size = pdf.get_size().unwrap_or(0);
                let pages = pdf.get_page_count().unwrap_or(0);
                println!(
                    "✓ {} ({} bytes, {} pages)",
                    path.display(),
                    format_bytes(size),
                    pages
                );
                valid_count += 1;
            }
            Err(e) => {
                println!("✗ {} - {}", path.display(), e);
                invalid_count += 1;
            }
        }
    }

    println!("\n{}", "=".repeat(60));
    println!("Valid: {}, Invalid: {}", valid_count, invalid_count);

    if invalid_count > 0 {
        anyhow::bail!("Validation failed for {} file(s)", invalid_count);
    }

    Ok(())
}

/// Show information about a PDF file
fn show_file_info(file: &PathBuf) -> Result<()> {
    let pdf = pdf::PdfFile::new(file);

    if let Err(e) = pdf.validate() {
        anyhow::bail!("Failed to validate PDF: {}", e);
    }

    let size = pdf.get_size()?;
    let pages = pdf.get_page_count()?;

    println!("PDF File Information:");
    println!("{}", "=".repeat(60));
    println!("Path: {}", file.display());
    println!("Name: {}", pdf.name);
    println!("Size: {} bytes", format_bytes(size));
    println!("Pages: {}", pages);

    Ok(())
}

/// Format bytes into human-readable string
fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(500), "500 B");
        assert_eq!(format_bytes(1024), "1.00 KB");
        assert_eq!(format_bytes(1536), "1.50 KB");
        assert_eq!(format_bytes(1048576), "1.00 MB");
        assert_eq!(format_bytes(1073741824), "1.00 GB");
    }

    #[test]
    fn test_cli_parse_gui() {
        let cli = Cli::parse_from(["pdf-merger", "--gui"]);
        assert!(cli.gui);
    }

    #[test]
    fn test_cli_parse_merge() {
        let cli = Cli::parse_from(["pdf-merger", "merge", "file1.pdf", "-o", "output.pdf"]);
        match cli.command {
            Some(Commands::Merge { input, output, .. }) => {
                assert_eq!(input.len(), 1);
                assert!(output.is_some());
            }
            _ => panic!("Expected Merge command"),
        }
    }

    #[test]
    fn test_cli_parse_history() {
        let cli = Cli::parse_from(["pdf-merger", "history", "-l", "5"]);
        match cli.command {
            Some(Commands::History { limit, .. }) => {
                assert_eq!(limit, 5);
            }
            _ => panic!("Expected History command"),
        }
    }

    #[test]
    fn test_cli_parse_stats() {
        let cli = Cli::parse_from(["pdf-merger", "stats"]);
        assert!(matches!(cli.command, Some(Commands::Stats { .. })));
    }

    #[test]
    fn test_cli_parse_validate() {
        let cli = Cli::parse_from(["pdf-merger", "validate", "file1.pdf"]);
        match cli.command {
            Some(Commands::Validate { files }) => {
                assert_eq!(files.len(), 1);
            }
            _ => panic!("Expected Validate command"),
        }
    }

    #[test]
    fn test_cli_parse_info() {
        let cli = Cli::parse_from(["pdf-merger", "info", "file.pdf"]);
        match cli.command {
            Some(Commands::Info { file }) => {
                assert_eq!(file.to_string_lossy(), "file.pdf");
            }
            _ => panic!("Expected Info command"),
        }
    }

    #[test]
    fn test_cli_default_gui() {
        let cli = Cli::parse_from(["pdf-merger"]);
        assert!(cli.gui); // Default is GUI mode
    }

    #[test]
    fn test_cli_verbose() {
        let cli = Cli::parse_from(["pdf-merger", "-v"]);
        assert!(cli.verbose);
    }

    #[test]
    fn test_cli_custom_db() {
        let cli = Cli::parse_from(["pdf-merger", "--db-path", "custom.db"]);
        assert_eq!(cli.db_path.to_string_lossy(), "custom.db");
    }
}
