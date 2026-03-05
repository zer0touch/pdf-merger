# PDF Merger 📑

A modern, slick GUI and CLI application for merging multiple PDF files into one. Built with Rust, featuring a beautiful Slint-based interface and SQLite-powered history tracking.

## ✨ Features

- **🎨 Beautiful GUI**: Modern, intuitive interface built with Slint
- **⚡ Fast CLI**: Command-line interface for scripting and automation
- **📊 History Tracking**: SQLite database stores all merge operations
- **🔍 PDF Validation**: Validate PDF files before merging
- **📈 Statistics**: Track merge history and file statistics
- **🚀 Cross-platform**: Works on Windows, macOS, and Linux

## 🛠️ Tech Stack

- **Rust** - Safe, fast systems programming
- **Slint** - Modern UI framework for cross-platform applications
- **SQLite** - Lightweight database for history tracking
- **lopdf** - PDF manipulation library
- **clap** - Command-line argument parsing

## 📦 Installation

### Prerequisites

- Rust 1.70 or later
- Cargo (Rust package manager)

### Build from Source

```bash
# Clone or navigate to the project directory
cd pdf-merger

# Build in release mode for optimal performance
cargo build --release

# The binary will be at target/release/pdf-merger
```

### Run Tests

```bash
cargo test
```

## 🚀 Usage

### GUI Mode (Default)

Simply run the application without arguments to launch the graphical interface:

```bash
./target/release/pdf-merger
# or
cargo run --release
```

### CLI Mode

#### Merge PDF Files

```bash
# Basic merge with auto-generated output name
./target/release/pdf-merger merge file1.pdf file2.pdf file3.pdf

# Specify output filename
./target/release/pdf-merger merge file1.pdf file2.pdf -o combined.pdf

# Merge without saving to history
./target/release/pdf-merger merge file1.pdf file2.pdf --no-history

# Verbose output
./target/release/pdf-merger merge file1.pdf file2.pdf -v
```

#### View Merge History

```bash
# Show last 10 merges (default)
./target/release/pdf-merger history

# Show last 20 merges with details
./target/release/pdf-merger history -l 20 --detailed

# Output as JSON
./target/release/pdf-merger history --json
```

#### Clear History

```bash
# Interactive confirmation
./target/release/pdf-merger clear

# Force clear without confirmation
./target/release/pdf-merger clear --force
```

#### View Statistics

```bash
# Human-readable statistics
./target/release/pdf-merger stats

# JSON output for scripting
./target/release/pdf-merger stats --json
```

#### Validate PDF Files

```bash
# Check if files are valid PDFs
./target/release/pdf-merger validate file1.pdf file2.pdf file3.pdf
```

#### Get File Information

```bash
# Show details about a single PDF
./target/release/pdf-merger info document.pdf
```

#### Launch GUI Explicitly

```bash
# Use custom database path
./target/release/pdf-merger gui --db-path /path/to/custom.db

# Or use the --gui flag
./target/release/pdf-merger --gui
```

## 📁 Project Structure

```
pdf-merger/
├── Cargo.toml          # Rust package manifest
├── build.rs            # Build script for Slint compilation
├── README.md           # This file
├── src/
│   ├── main.rs         # Application entry point
│   ├── cli.rs          # CLI command handling
│   ├── db.rs           # SQLite database operations
│   ├── gui.rs          # GUI implementation with Slint
│   └── pdf.rs          # PDF merging logic
└── ui/
    └── main.slint      # Slint UI definition file
```

## 🎨 GUI Features

### Merge Tab
- **File List**: Add, remove, and manage PDF files to merge
- **Output Settings**: Choose output filename or use auto-generated name
- **Live Statistics**: See total pages, file size, and count in real-time
- **Progress Indicator**: Visual feedback during merge operations

### History Tab
- **Merge Records**: View all past merge operations
- **Statistics Dashboard**: Total merges and cumulative file size
- **Individual Deletion**: Remove specific merge records
- **Clear All**: Reset entire history

### About Tab
- Application information and version
- Technology stack overview
- Credits and licensing

## 🔧 Configuration

### Database Location

By default, the SQLite database is stored as `pdf_merger_history.db` in the current working directory. You can customize this:

```bash
# CLI mode
./target/release/pdf-merger --db-path /path/to/database.db merge file1.pdf

# GUI mode
./target/release/pdf-merger gui --db-path /path/to/database.db
```

### Logging

Enable verbose logging for debugging:

```bash
./target/release/pdf-merger -v merge file1.pdf file2.pdf
```

## 📝 Examples

### Example 1: Merge Multiple PDFs via CLI

```bash
# Merge all PDF files in a directory (Linux/macOS)
./target/release/pdf-merger merge *.pdf -o all_combined.pdf

# Merge specific files with custom output
./target/release/pdf-merger merge chapter1.pdf chapter2.pdf chapter3.pdf -o book.pdf
```

### Example 2: Scripting with JSON Output

```bash
#!/bin/bash

# Get merge statistics in JSON format
./target/release/pdf-merger stats --json > stats.json

# View history in JSON for processing
./target/release/pdf-merger history --json | jq '.[0].output_path'
```

### Example 3: Batch Processing

```bash
#!/bin/bash

# Merge PDFs from multiple directories
for dir in docs/*/; do
    ./target/release/pdf-merger merge "$dir"*.pdf -o "${dir%/}_combined.pdf"
done
```

## 🐛 Troubleshooting

### Build Errors

If you encounter build errors, ensure you have the latest Rust toolchain:

```bash
rustup update
cargo clean
cargo build --release
```

### PDF Validation Errors

If a file fails validation:

1. Ensure the file is actually a valid PDF
2. Check that you have read permissions for the file
3. Verify the file is not corrupted

### Database Issues

If you encounter database errors:

```bash
# Delete the database and start fresh (loses history)
rm pdf_merger_history.db

# Or use a different database path
./target/release/pdf-merger --db-path /tmp/test.db merge file1.pdf
```

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

## 📄 License

This project is licensed under the MIT License - see the LICENSE file for details.

## 🙏 Acknowledgments

- [Slint](https://slint.dev/) - For the amazing UI framework
- [lopdf](https://github.com/jmdaoust/lopdf) - For PDF manipulation
- [SQLite](https://www.sqlite.org/) - For reliable data storage
- The Rust community for the excellent ecosystem

## 📞 Support

For issues, questions, or suggestions:
- Open an issue on GitHub
- Check existing documentation
- Review the source code for examples

---

Built with ❤️ using Rust and Slint