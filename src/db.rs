//! Database module for managing merge history using SQLite

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Represents a merge operation record in the database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergeRecord {
    pub id: i64,
    pub output_path: String,
    pub input_files: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub file_size_bytes: u64,
}

/// Database manager for PDF merge history
pub struct PdfMergerDb {
    conn: Connection,
}

impl PdfMergerDb {
    /// Create a new database instance and initialize schema if needed
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path_ref = path.as_ref();

        // Try to create parent directory if it doesn't exist
        if let Some(parent) = path_ref.parent() {
            if !parent.exists() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
            }
        }

        let conn = Connection::open(path_ref)
            .with_context(|| format!("Failed to open database: {}", path_ref.display()))?;

        // Enable foreign keys and WAL mode for better performance
        conn.pragma_update(None, "foreign_keys", "ON")
            .context("Failed to enable foreign keys")?;
        conn.pragma_update(None, "journal_mode", "WAL")
            .context("Failed to enable WAL mode")?;

        Self::create_tables(&conn).context("Failed to create database tables")?;

        Ok(Self { conn })
    }

    /// Create database tables if they don't exist
    fn create_tables(conn: &Connection) -> Result<()> {
        conn.execute(
            "CREATE TABLE IF NOT EXISTS merge_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                output_path TEXT NOT NULL UNIQUE,
                input_files TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                file_size_bytes INTEGER NOT NULL
            )",
            [],
        )
        .context("Failed to create merge_history table")?;

        // Create index for faster lookups by date
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_created_at ON merge_history(created_at DESC)",
            [],
        )
        .context("Failed to create index")?;

        Ok(())
    }

    /// Insert a new merge record into the database
    pub fn insert_merge(
        &self,
        output_path: String,
        input_files: Vec<String>,
        file_size_bytes: u64,
    ) -> Result<i64> {
        let created_at = Utc::now().timestamp();
        let input_files_json =
            serde_json::to_string(&input_files).context("Failed to serialize input files")?;

        let mut stmt = self
            .conn
            .prepare(
                "INSERT INTO merge_history (output_path, input_files, created_at, file_size_bytes)
             VALUES (?1, ?2, ?3, ?4)",
            )
            .context("Failed to prepare insert statement")?;

        let id = stmt
            .execute(params![
                output_path,
                input_files_json,
                created_at,
                file_size_bytes as i64,
            ])
            .context("Failed to insert merge record")?;

        Ok(id as i64)
    }

    /// Get all merge records ordered by creation date (newest first)
    pub fn get_all_merges(&self) -> Result<Vec<MergeRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, output_path, input_files, created_at, file_size_bytes
              FROM merge_history ORDER BY created_at DESC",
            )
            .context("Failed to prepare select statement")?;

        let records = stmt.query_map([], |row| {
            let input_files_str: String = row.get(2)?;
            let input_files = serde_json::from_str(&input_files_str).unwrap_or_default();
            let ts: i64 = row.get(3)?;
            let created_at = DateTime::<Utc>::from_timestamp(ts, 0)
                .unwrap_or_else(|| DateTime::<Utc>::from_timestamp(0, 0).unwrap());

            Ok(MergeRecord {
                id: row.get(0)?,
                output_path: row.get(1)?,
                input_files,
                created_at,
                file_size_bytes: row.get::<_, i64>(4)? as u64,
            })
        })?;

        records
            .map(|r| r.context("Failed to read merge record"))
            .collect()
    }

    /// Get a specific merge record by ID
    pub fn get_merge(&self, id: i64) -> Result<Option<MergeRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, output_path, input_files, created_at, file_size_bytes
              FROM merge_history WHERE id = ?1",
            )
            .context("Failed to prepare select statement")?;

        let record = stmt.query_row([id], |row| {
            let input_files_str: String = row.get(2)?;
            let input_files = serde_json::from_str(&input_files_str).unwrap_or_default();
            let ts: i64 = row.get(3)?;
            let created_at = DateTime::<Utc>::from_timestamp(ts, 0)
                .unwrap_or_else(|| DateTime::<Utc>::from_timestamp(0, 0).unwrap());

            Ok(MergeRecord {
                id: row.get(0)?,
                output_path: row.get(1)?,
                input_files,
                created_at,
                file_size_bytes: row.get::<_, i64>(4)? as u64,
            })
        });

        match record {
            Ok(r) => Ok(Some(r)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(anyhow::anyhow!(e)).context("Failed to query merge record"),
        }
    }

    /// Delete a merge record by ID
    pub fn delete_merge(&self, id: i64) -> Result<usize> {
        self.conn
            .execute("DELETE FROM merge_history WHERE id = ?1", [id])
            .context("Failed to delete merge record")
    }

    /// Clear all merge history
    pub fn clear_history(&self) -> Result<usize> {
        self.conn
            .execute("DELETE FROM merge_history", [])
            .context("Failed to clear history")
    }

    /// Get recent merges (last N records)
    pub fn get_recent_merges(&self, limit: usize) -> Result<Vec<MergeRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, output_path, input_files, created_at, file_size_bytes
              FROM merge_history ORDER BY created_at DESC LIMIT ?1",
            )
            .context("Failed to prepare select statement")?;

        let records = stmt.query_map([limit as i64], |row| {
            let input_files_str: String = row.get(2)?;
            let input_files = serde_json::from_str(&input_files_str).unwrap_or_default();
            let ts: i64 = row.get(3)?;
            let created_at = DateTime::<Utc>::from_timestamp(ts, 0)
                .unwrap_or_else(|| DateTime::<Utc>::from_timestamp(0, 0).unwrap());

            Ok(MergeRecord {
                id: row.get(0)?,
                output_path: row.get(1)?,
                input_files,
                created_at,
                file_size_bytes: row.get::<_, i64>(4)? as u64,
            })
        })?;

        records
            .map(|r| r.context("Failed to read merge record"))
            .collect()
    }

    /// Get total number of merge records
    pub fn get_total_count(&self) -> Result<i64> {
        self.conn
            .query_row("SELECT COUNT(*) FROM merge_history", [], |row| {
                row.get::<_, i64>(0)
            })
            .context("Failed to get total count")
    }

    /// Get statistics about merge history
    pub fn get_statistics(&self) -> Result<(i64, u64)> {
        self.conn
            .query_row(
                "SELECT COUNT(*), COALESCE(SUM(file_size_bytes), 0) FROM merge_history",
                [],
                |row| Ok((row.get(0)?, row.get::<_, i64>(1)? as u64)),
            )
            .context("Failed to get statistics")
    }

    /// Get the underlying connection (for advanced operations if needed)
    pub fn connection(&self) -> &Connection {
        &self.conn
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn create_test_db() -> PdfMergerDb {
        let path = "/tmp/test_pdf_merger.db";
        // Clean up any existing test database
        let _ = fs::remove_file(path);

        PdfMergerDb::new(path).expect("Failed to create test database")
    }

    #[test]
    fn test_insert_and_retrieve() {
        let db = create_test_db();

        let output_path = "/tmp/test_output.pdf".to_string();
        let input_files = vec!["/tmp/file1.pdf".to_string(), "/tmp/file2.pdf".to_string()];

        let id = db
            .insert_merge(output_path.clone(), input_files.clone(), 1024)
            .expect("Failed to insert merge");

        let record = db.get_merge(id).unwrap().expect("Record should exist");

        assert_eq!(record.id, id);
        assert_eq!(record.output_path, output_path);
        assert_eq!(record.input_files.len(), 2);
    }

    #[test]
    fn test_get_recent_merges() {
        let db = create_test_db();

        // Insert multiple records
        for i in 0..5 {
            let _ = db.insert_merge(
                format!("/tmp/output{}.pdf", i),
                vec![format!("/tmp/file{}.pdf", i)],
                1024,
            );
        }

        let recent = db.get_recent_merges(3).unwrap();
        assert_eq!(recent.len(), 3);
    }

    #[test]
    fn test_delete_merge() {
        let db = create_test_db();

        let id = db
            .insert_merge(
                "/tmp/test.pdf".to_string(),
                vec!["/tmp/file1.pdf".to_string()],
                1024,
            )
            .expect("Failed to insert merge");

        let deleted = db.delete_merge(id).unwrap();
        assert_eq!(deleted, 1);

        let record = db.get_merge(id).unwrap();
        assert!(record.is_none());
    }

    #[test]
    fn test_statistics() {
        let db = create_test_db();

        let _ = db.insert_merge(
            "/tmp/out1.pdf".to_string(),
            vec!["/tmp/f1.pdf".to_string()],
            1024,
        );
        let _ = db.insert_merge(
            "/tmp/out2.pdf".to_string(),
            vec!["/tmp/f2.pdf".to_string()],
            2048,
        );

        let (count, total_size) = db.get_statistics().unwrap();
        assert_eq!(count, 2);
        assert_eq!(total_size, 3072);
    }
}
