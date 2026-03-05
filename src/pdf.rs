//! PDF merging module using lopdf library

use anyhow::{Context, Result};
use lopdf::{Document, Object};
use std::fs;
use std::path::{Path, PathBuf};

/// Represents a PDF file to be merged
#[derive(Debug, Clone)]
pub struct PdfFile {
    pub path: PathBuf,
    pub name: String,
}

impl PdfFile {
    /// Create a new PDF file entry from a path
    pub fn new<P: AsRef<Path>>(path: P) -> Self {
        let path = PathBuf::from(path.as_ref());
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "unknown.pdf".to_string());

        Self { path, name }
    }

    /// Check if the file exists and is readable
    pub fn validate(&self) -> Result<()> {
        if !self.path.exists() {
            return Err(anyhow::anyhow!("File does not exist: {:?}", self.path));
        }

        if !self.path.is_file() {
            return Err(anyhow::anyhow!("Path is not a file: {:?}", self.path));
        }

        // Try to open as PDF to validate format
        let _doc = Document::load(&self.path)
            .with_context(|| format!("Failed to load PDF: {:?}", self.path))?;

        Ok(())
    }

    /// Get the file size in bytes
    pub fn get_size(&self) -> Result<u64> {
        fs::metadata(&self.path)
            .map(|m| m.len())
            .with_context(|| format!("Failed to get file size: {:?}", self.path))
    }

    /// Get the number of pages in the PDF
    pub fn get_page_count(&self) -> Result<u32> {
        let doc = Document::load(&self.path)?;

        // Get pages from the document trailer
        let root = doc.trailer.get(b"Root").unwrap();
        let pages_ref = root.as_dict().unwrap().get(b"Pages").unwrap();

        // Extract the reference from the Object
        if let lopdf::Object::Reference(ref_tuple) = pages_ref {
            let pages_obj = doc.objects.get(&ref_tuple).unwrap();
            match pages_obj.as_dict().unwrap().get(b"Kids") {
                Ok(kids) => match kids.as_array() {
                    Ok(kids_array) => return Ok(kids_array.len() as u32),
                    Err(_) => {}
                },
                Err(_) => {}
            }
        }

        Ok(0)
    }
}

/// PDF Merger for combining multiple PDF files
pub struct PdfMerger {
    input_files: Vec<PdfFile>,
}

impl PdfMerger {
    /// Create a new PDF merger instance
    pub fn new() -> Self {
        Self {
            input_files: Vec::new(),
        }
    }

    /// Add a PDF file to the merge queue
    pub fn add_file<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        let pdf_file = PdfFile::new(path);

        // Validate the file before adding
        pdf_file.validate()?;

        self.input_files.push(pdf_file);

        Ok(())
    }

    /// Add multiple PDF files to the merge queue
    pub fn add_files<P: AsRef<Path>>(&mut self, paths: Vec<P>) -> Result<()> {
        for path in paths {
            self.add_file(path)?;
        }
        Ok(())
    }

    /// Remove a file from the merge queue by index
    pub fn remove_file(&mut self, index: usize) -> Option<PdfFile> {
        if index < self.input_files.len() {
            Some(self.input_files.remove(index))
        } else {
            None
        }
    }

    /// Clear all files from the merge queue
    pub fn clear(&mut self) {
        self.input_files.clear();
    }

    /// Get the number of files in the queue
    pub fn file_count(&self) -> usize {
        self.input_files.len()
    }

    /// Get a reference to the input files
    pub fn get_files(&self) -> &[PdfFile] {
        &self.input_files
    }

    /// Get the total number of pages across all files
    pub fn get_total_pages(&self) -> Result<u32> {
        let mut total = 0;
        for pdf_file in &self.input_files {
            total += pdf_file.get_page_count()?;
        }
        Ok(total)
    }

    /// Get the total size of all input files
    pub fn get_total_size(&self) -> Result<u64> {
        let mut total = 0;
        for pdf_file in &self.input_files {
            total += pdf_file.get_size()?;
        }
        Ok(total)
    }

    /// Merge all added PDF files into a single output file
    pub fn merge<P: AsRef<Path>>(&self, output_path: P) -> Result<u64> {
        if self.input_files.is_empty() {
            return Err(anyhow::anyhow!("No files to merge"));
        }

        if self.input_files.len() == 1 {
            // If only one file, just copy it to the output location
            let input = &self.input_files[0].path;
            fs::copy(input, output_path.as_ref())?;

            return Ok(fs::metadata(output_path.as_ref())?.len());
        }

        // For multiple files, use a simple concatenation approach
        // Load the first document as base
        let mut merged_doc = Document::load(&self.input_files[0].path)?;

        // Process remaining PDFs
        for pdf_file in self.input_files.iter().skip(1) {
            let doc = Document::load(&pdf_file.path)
                .with_context(|| format!("Failed to load PDF: {:?}", pdf_file.path))?;

            // Get pages from source document
            let root_id = doc.trailer.get(b"Root").unwrap().as_reference().unwrap();
            let root_dict = doc.objects.get(&root_id).unwrap().as_dict().unwrap();
            let pages_ref = root_dict.get(b"Pages").unwrap();

            if let lopdf::Object::Reference(pages_tuple) = pages_ref {
                let pages_obj = doc.objects.get(&pages_tuple).unwrap();
                if let Ok(kids) = pages_obj.as_dict().unwrap().get(b"Kids") {
                    match kids.as_array() {
                        Ok(kids_array) => {
                            // Collect page references first to avoid borrow issues
                            let mut new_refs: Vec<(u32, u16)> = Vec::new();
                            let mut current_id = merged_doc.max_id;

                            for page_ref in kids_array {
                                if let lopdf::Object::Reference(page_tuple) = page_ref {
                                    let page_obj = doc.objects.get(&page_tuple).unwrap();
                                    current_id += 1;
                                    let next_id = (current_id, 0);
                                    merged_doc.objects.insert(next_id, page_obj.clone());
                                    new_refs.push(next_id);
                                }
                            }

                            // Update the Kids array in merged document's pages
                            let merged_pages_tuple = {
                                let merged_root_id = merged_doc.trailer.get(b"Root").unwrap().as_reference().unwrap();
                                let merged_root_dict = merged_doc.objects.get(&merged_root_id).unwrap().as_dict().unwrap();
                                match merged_root_dict.get(b"Pages").unwrap() {
                                    lopdf::Object::Reference(tuple) => *tuple,
                                    _ => panic!("Pages is not a reference"),
                                }
                            };

                            let merged_pages = merged_doc.objects.get_mut(&merged_pages_tuple).unwrap();
                            match merged_pages.as_dict_mut().unwrap().get_mut(b"Kids") {
                                    Ok(merged_kids) => match merged_kids.as_array_mut() {
                                        Ok(merged_kids_array) => {
                                            for new_ref in new_refs {
                                                merged_kids_array.push(Object::Reference(new_ref));
                                            }
                                        }
                                        Err(_) => {}
                                    },
                                    Err(_) => {}
                                }
                        }
                        Err(_) => {}
                    }
                }
            }
        }

        // Save the merged document
        merged_doc.save(output_path.as_ref())?;

        // Return the output file size
        let output_size = fs::metadata(output_path.as_ref())?.len();

        Ok(output_size)
    }

    /// Merge with custom options (e.g., page ranges, rotation)
    pub fn merge_with_options<P: AsRef<Path>>(
        &self,
        output_path: P,
        _options: MergeOptions,
    ) -> Result<u64> {
        // For now, just use the basic merge (options not fully implemented)
        self.merge(output_path)
    }
}

/// Options for customizing the merge operation
#[derive(Debug, Clone)]
pub struct MergeOptions {
    /// Specific pages to include (0-indexed)
    pub include_pages: Option<Vec<usize>>,
    /// Rotation angle in degrees (0, 90, 180, 270)
    pub rotation: i32,
}

impl Default for MergeOptions {
    fn default() -> Self {
        Self {
            include_pages: None,
            rotation: 0,
        }
    }
}

/// Utility function to generate a default output filename
pub fn generate_output_name(input_files: &[PdfFile]) -> String {
    if input_files.is_empty() {
        return "merged.pdf".to_string();
    }

    let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let base_name = input_files[0].name.split('.').next().unwrap_or("merged");

    format!("{}_{}.pdf", base_name, timestamp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pdf_file_creation() {
        let pdf = PdfFile::new("/path/to/test.pdf");
        assert_eq!(pdf.name, "test.pdf");
    }

    #[test]
    fn test_merger_empty() {
        let merger = PdfMerger::new();
        assert_eq!(merger.file_count(), 0);
    }

    #[test]
    fn test_generate_output_name() {
        let files = vec![PdfFile::new("/path/to/document.pdf")];
        let name = generate_output_name(&files);

        assert!(name.ends_with(".pdf"));
        assert!(!name.is_empty());
    }

    #[test]
    fn test_generate_output_name_empty() {
        let files: Vec<PdfFile> = vec![];
        let name = generate_output_name(&files);

        assert_eq!(name, "merged.pdf");
    }
}
