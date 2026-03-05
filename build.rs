//! Build script for PDF Merger application
//! Compiles Slint UI files into Rust code

use std::env;
use std::path::PathBuf;

fn main() {
    // Get the current directory (where Cargo.toml is located)
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();

    // Path to the Slint UI files
    let ui_dir = PathBuf::from(&manifest_dir).join("ui");

    // Compile all .slint files in the ui directory
    slint_build::compile(PathBuf::from(&ui_dir).join("main.slint")).unwrap();

    // Tell Cargo to rerun this build script if any .slint files change
    println!("cargo:rerun-if-changed=ui/main.slint");

    // Also rerun if the ui directory structure changes
    println!("cargo:rerun-if-changed=ui");
}
