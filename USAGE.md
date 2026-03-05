# PDF Merger - Usage Guide & Project Summary

## 📋 Overview

PDF Merger is a modern, cross-platform application built with Rust that allows you to merge multiple PDF files into one. It features both a graphical user interface (GUI) using the Slint framework and a command-line interface (CLI) for scripting and automation. All merge operations are tracked in an SQLite database for easy history management.

## 🎯 Features

### Core Functionality
- **PDF Merging**: Combine multiple PDF files into a single document
- **File Validation**: Verify PDF integrity before merging
- **History Tracking**: SQLite database stores all merge operations with timestamps
- **Statistics**: View total merges, cumulative file sizes, and averages

### User Interfaces
- **GUI Mode**: Modern, intuitive interface with tabbed navigation
  - Merge Tab: Add files, configure output, view statistics
  - History Tab: View and manage merge history
  - About Tab: Application information and credits
- **CLI Mode**: Full command-line support for scripting and automation

### Technical Features
- Cross-platform compatibility (Windows, macOS, Linux)
- Fast and efficient PDF processing with lopdf library
- Reliable data persistence with SQLite
- Comprehensive error handling and logging

## 📦 Installation & Building

### Prerequisites
- Rust 1.70 or later (install via rustup: https://rustup.rs)
- Cargo (included with Rust installation)

### Build Instructions

```bash
# Clone the repository

# Navigate to the project directory
cd pdf-merger

# Build in debug mode (faster compilation)
cargo build

# Build in release mode (optimized, recommended for production)
cargo build --release

# Run tests
cargo test

# The binary will be located at:
# Debug: target/debug/pdf-merger
# Release: target/release/pdf-merger
```

## 🚀 Usage

### GUI Mode (Default)

Simply run the application without arguments to launch the graphical interface:

```bash
# Debug build
./target/debug/pdf-merger

# Release build
./target/release/pdf-merger

# Or use cargo directly
cargo run --release
```

#### GUI Features

**Merge Tab:**
1. Click "Add Files" to select multiple PDF files
2. View file count, total pages, and total size in real-time
3. Configure output filename or use the default
4. Click "Merge PDFs" to combine all selected files

**History Tab:**
- View statistics: total merges and cumulative file size
- See recent merge operations with dates and details
- Delete individual merge records or clear entire history

**About Tab:**
- Application version and description
- Technology stack information
- Credits and acknowledgments

### CLI Mode

#### Merge PDF Files

```bash
# Basic merge with auto-generated output name
./target/release/pdf-merger merge file1.pdf file2.pdf file3.pdf

# Specify custom output filename
./target/release/pdf-merger merge file1.pdf file2.pdf -o combined.pdf

# Merge without saving to history
./target/release/pdf-merger merge file1.pdf file2.pdf --no-history

# Verbose output for debugging
./target/release/pdf-merger -v merge file1.pdf file2.pdf

# Use custom database location
./target/release/pdf-merger --db-path /path/to/custom.db merge file1.pdf file2.pdf
```

#### View Merge History

```bash
# Show last 10 merges (default)
./target/release/pdf-merger history

# Show last 20 merges
./target/release/pdf-merger history -l 20

# Show detailed information including all input files
./target/release/pdf-merger history --detailed

# Output as JSON for scripting
./target/release/pdf-merger history --json

# Combine options
./target/release/pdf-merger history -l 50 --detailed --json
```

#### Clear History

```bash
# Interactive confirmation (prompts before clearing)
./target/release/pdf-merger clear

# Force clear without confirmation
./target/release/pdf-merger clear --force
```

#### View Statistics

```bash
# Human-readable statistics
./target/release/pdf-merger stats

# JSON output for scripting/automation
./target/release/pdf-merger stats --json
```

#### Validate PDF Files

```bash
# Check if files are valid PDFs before merging
./target/release/pdf-merger validate file1.pdf file2.pdf file3.pdf

# Validate all PDFs in a directory (Linux/macOS)
./target/release/pdf-merger validate *.pdf
```

#### Get File Information

```bash
# Show details about a single PDF file
./target/release/pdf-merger info document.pdf

# Displays: path, name, size, and page count
```

#### Launch GUI Explicitly

```bash
# Use --gui flag (same as running without arguments)
./target/release/pdf-merger --gui

# GUI with custom database path
./target/release/pdf-merger gui --db-path /path/to/custom.db
```

## 📁 Project Structure

```
pdf-merger/
├── Cargo.toml              # Rust package manifest with dependencies
├── build.rs                # Build script for Slint UI compilation
├── README.md               # Project overview and quick start
├── USAGE.md                # This comprehensive usage guide
├── src/
│   ├── main.rs            # Application entry point, CLI routing
│   ├── cli.rs             # Command-line interface implementation
│   ├── db.rs              # SQLite database operations and schema
│   ├── gui.rs             # GUI implementation with Slint integration
│   └── pdf.rs             # PDF merging logic using lopdf library
├── ui/
│   └── main.slint         # Slint UI definition file (declarative)
├── target/                # Build artifacts (generated)
│   ├── debug/            # Debug build binaries
│   └── release/          # Release build binaries
└── pdf_merger_history.db  # SQLite database (created on first run)
```

## 🔧 Configuration

### Database Location

By default, the SQLite database is stored as `pdf_merger_history.db` in the current working directory. You can customize this:

```bash
# CLI mode with custom database
./target/release/pdf-merger --db-path /path/to/database.db merge file1.pdf

# GUI mode with custom database
./target/release/pdf-merger gui --db-path /path/to/database.db
```

### Logging

Enable verbose logging for debugging:

```bash
# Verbose mode shows detailed operation logs
./target/release/pdf-merger -v merge file1.pdf file2.pdf

# Or use environment variable for tracing
RUST_LOG=debug ./target/release/pdf-merger merge file1.pdf
```

## 📝 Examples

### Example 1: Merge Multiple PDFs via CLI

```bash
#!/bin/bash

# Merge all PDF files in a directory (Linux/macOS)
./target/release/pdf-merger merge *.pdf -o all_combined.pdf

# Merge specific files with custom output
./target/release/pdf-merger merge chapter1.pdf chapter2.pdf chapter3.pdf -o book.pdf

# Merge with verbose output
./target/release/pdf-merger -v merge doc1.pdf doc2.pdf -o result.pdf
```

### Example 2: Scripting with JSON Output

```bash
#!/bin/bash

# Get merge statistics in JSON format
./target/release/pdf-merger stats --json > stats.json

# View history in JSON for processing
./target/release/pdf-merger history --json | jq '.[0].output_path'

# Get count of total merges
./target/release/pdf-merger stats --json | jq '.total_merges'
```

### Example 3: Batch Processing

```bash
#!/bin/bash

# Merge PDFs from multiple directories
for dir in docs/*/; do
    echo "Processing $dir..."
    ./target/release/pdf-merger merge "$dir"*.pdf -o "${dir%/}_combined.pdf"
done

# Merge PDFs with date-based naming
for file in reports/*.pdf; do
    ./target/release/pdf-merger merge "$file" -o "merged_$(basename "$file" .pdf)_$(date +%Y%m%d).pdf"
done
```

### Example 4: Validation Before Merging

```bash
#!/bin/bash

# Validate files first
./target/release/pdf-merger validate file1.pdf file2.pdf file3.pdf

if [ $? -eq 0 ]; then
    echo "All files are valid, proceeding with merge..."
    ./target/release/pdf-merger merge file1.pdf file2.pdf file3.pdf -o combined.pdf
else
    echo "Some files are invalid, aborting merge"
    exit 1
fi
```

## 🛠️ Technical Details

### Dependencies

- **slint (1.4)**: Modern UI framework for cross-platform applications
- **rusqlite (0.31)**: SQLite database bindings with bundled SQLite
- **lopdf (0.34)**: PDF manipulation library for reading and writing PDFs
- **clap (4.5)**: Command-line argument parsing with derive macros
- **tokio (1.38)**: Async runtime for future async operations
- **rfd (0.14)**: Native file dialogs for GUI file selection
- **anyhow (1.0)**: Error handling with context propagation
- **thiserror (1.0)**: Error type generation
- **tracing (0.1)**: Application logging and diagnostics
- **uuid (1.8)**: Unique identifier generation
- **chrono (0.4)**: Date and time handling with timezone support
- **serde (1.0)**: Serialization for database storage
- **serde_json (1.0)**: JSON serialization for API output

### Database Schema

The SQLite database stores merge history with the following schema:

```sql
CREATE TABLE merge_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    output_path TEXT NOT NULL UNIQUE,
    input_files TEXT NOT NULL,  -- JSON array of file paths
    created_at INTEGER NOT NULL, -- Unix timestamp
    file_size_bytes INTEGER NOT NULL
);

CREATE INDEX idx_created_at ON merge_history(created_at DESC);
```

### PDF Merging Algorithm

The application uses the lopdf library to merge PDFs:

1. Load the first PDF as the base document
2. For each additional PDF:
   - Extract page references from the source document
   - Clone page objects into the merged document with new IDs
   - Update the Kids array in the Pages dictionary
3. Save the merged document to the output path

## 🐛 Troubleshooting

### Build Errors

If you encounter build errors:

```bash
# Update Rust toolchain to latest stable version
rustup update

# Clean build artifacts and rebuild
cargo clean
cargo build --release

# Check for specific errors with verbose output
cargo build -vv
```

### PDF Validation Errors

If a file fails validation:

1. Ensure the file is actually a valid PDF (check with `file command`)
2. Verify you have read permissions for the file
3. Check that the file is not corrupted or password-protected
4. Try opening the PDF in a standard PDF viewer to confirm it's valid

### Database Issues

If you encounter database errors:

```bash
# Delete the database and start fresh (loses history)
rm pdf_merger_history.db

# Or use a different database path
./target/release/pdf-merger --db-path /tmp/test.db merge file1.pdf

# Check database integrity
sqlite3 pdf_merger_history.db "PRAGMA integrity_check;"
```

### GUI Not Starting

If the GUI fails to start:

1. Check for display/server issues (especially on remote connections)
2. Try running with verbose logging: `./target/release/pdf-merger -v`
3. Check system requirements for Slint (OpenGL or software rendering)
4. Try CLI mode instead: `./target/release/pdf-merger merge file1.pdf`

### Platform-Specific Issues

**macOS:**
- May need to allow the application in System Preferences > Security & Privacy
- If using Rosetta on Apple Silicon, consider native ARM build

**Linux:**
- Ensure display server (X11/Wayland) is running
- May need to install additional dependencies: `libxcb`, `libxkbcommon`

**Windows:**
- Ensure Visual C++ Redistributables are installed
- May need to adjust antivirus settings for unsigned binaries

## 🤝 Contributing

Contributions are welcome! Here's how to get started:

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

### Development Workflow

```bash
# Make changes to source code
# Edit files in src/ or ui/ directories

# Run tests after each change
cargo test

# Check for warnings and formatting issues
cargo clippy -- -D warnings
cargo fmt --check

# Build and test the application
cargo build
./target/debug/pdf-merger
```

## 📊 Performance Considerations

### Memory Usage
- PDF merging is memory-intensive for large files
- Consider processing smaller batches for very large documents
- The application loads entire PDFs into memory

### Speed Optimization
- Release builds are significantly faster than debug builds
- Use `cargo build --release` for production use
- SQLite WAL mode is enabled for better concurrent access

### File Size Limits
- No hard limit on file size, but performance degrades with very large PDFs
- Recommended: Keep individual files under 100MB for best performance
- For very large merges, consider splitting into smaller batches

## 📄 License

This project is licensed under the MIT License. See the LICENSE file for details.

## 🙏 Acknowledgments

- **Slint Team**: For the amazing UI framework
- **lopdf Contributors**: For PDF manipulation capabilities
- **SQLite Team**: For reliable data storage
- **Rust Community**: For the excellent ecosystem and tooling

## 📞 Support

For issues, questions, or suggestions:
- Open an issue on the project repository
- Check existing documentation and examples
- Review the source code for implementation details

## 🎓 Learning Resources

### Slint Framework
- Official Documentation: https://slint.dev/docs/
- Tutorials: https://slint.dev/tutorial/
- Examples: https://github.com/slint-ui/slint/tree/master/examples

### Rust Programming
- The Book: https://doc.rust-lang.org/book/
- Rust by Example: https://doc.rust-lang.org/rust-by-example/
- Clippy Linter: https://rust-lang.github.io/rust-clippy/

### PDF Format
- PDF Reference (Adobe): https://www.adobe.com/content/dam/acom/en/devnet/pdf/pdfs/PDF32000_2008.pdf
- lopdf Documentation: https://docs.rs/lopdf/

---

**Built with ❤️ using Rust, Slint, SQLite, and lopdf**
