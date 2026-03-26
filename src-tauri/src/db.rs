use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::errors::AppError;

pub struct AppDatabase {
    pub conn: Mutex<Connection>,
    pub db_dir: Mutex<PathBuf>,
}

const DB_FILENAME: &str = "prettywriter.db";

impl AppDatabase {
    pub fn open(db_dir: &Path) -> Result<Self, AppError> {
        std::fs::create_dir_all(db_dir).ok();
        let db_path = db_dir.join(DB_FILENAME);
        let conn = Connection::open(&db_path)?;

        conn.execute_batch("PRAGMA journal_mode=WAL;")?;
        conn.execute_batch("PRAGMA foreign_keys=ON;")?;

        Self::run_migrations(&conn)?;

        Ok(AppDatabase {
            conn: Mutex::new(conn),
            db_dir: Mutex::new(db_dir.to_path_buf()),
        })
    }

    /// Move DB files to a new directory and reopen the connection.
    pub fn relocate(&self, new_dir: &Path) -> Result<(), String> {
        let mut conn = self.conn.lock().unwrap();
        let mut current_dir = self.db_dir.lock().unwrap();

        // Checkpoint WAL so all data is in the main file
        conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .map_err(|e| e.to_string())?;

        // Close old connection by replacing it temporarily
        let old_dir = current_dir.clone();
        let old_db = old_dir.join(DB_FILENAME);
        let new_db = new_dir.join(DB_FILENAME);

        std::fs::create_dir_all(new_dir).map_err(|e| e.to_string())?;

        // Close the current connection
        drop(conn);

        // Move files
        if old_db != new_db {
            if old_db.exists() {
                std::fs::copy(&old_db, &new_db).map_err(|e| e.to_string())?;
                std::fs::remove_file(&old_db).ok();
            }
            // Clean up WAL/SHM from old location
            let old_wal = old_dir.join("prettywriter.db-wal");
            let old_shm = old_dir.join("prettywriter.db-shm");
            std::fs::remove_file(&old_wal).ok();
            std::fs::remove_file(&old_shm).ok();
        }

        // Reopen at new location
        let new_conn = Connection::open(&new_db).map_err(|e| e.to_string())?;
        new_conn
            .execute_batch("PRAGMA journal_mode=WAL;")
            .map_err(|e| e.to_string())?;
        new_conn
            .execute_batch("PRAGMA foreign_keys=ON;")
            .map_err(|e| e.to_string())?;

        // Swap in the new connection and path
        conn = self.conn.lock().unwrap();
        *conn = new_conn;
        *current_dir = new_dir.to_path_buf();

        Ok(())
    }

    fn run_migrations(conn: &Connection) -> Result<(), AppError> {
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS categories (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                parent_id INTEGER REFERENCES categories(id) ON DELETE CASCADE,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS documents (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL DEFAULT 'Untitled',
                body TEXT NOT NULL DEFAULT '',
                tags TEXT NOT NULL DEFAULT '[]',
                category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            ",
        )?;
        Ok(())
    }
}

/// Accepts a path like "poems/2026/March" and creates any missing category
/// nodes, returning the leaf category ID.
pub fn ensure_category_path(conn: &Connection, path: &str) -> Result<i64, AppError> {
    let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    if parts.is_empty() {
        return Err(AppError::NotFound("Empty category path".to_string()));
    }

    let mut parent_id: Option<i64> = None;

    for part in &parts {
        let existing: Option<i64> = if let Some(pid) = parent_id {
            conn.query_row(
                "SELECT id FROM categories WHERE name = ?1 AND parent_id = ?2",
                rusqlite::params![part, pid],
                |row| row.get(0),
            )
            .ok()
        } else {
            conn.query_row(
                "SELECT id FROM categories WHERE name = ?1 AND parent_id IS NULL",
                rusqlite::params![part],
                |row| row.get(0),
            )
            .ok()
        };

        parent_id = Some(match existing {
            Some(id) => id,
            None => {
                conn.execute(
                    "INSERT INTO categories (name, parent_id) VALUES (?1, ?2)",
                    rusqlite::params![part, parent_id],
                )?;
                conn.last_insert_rowid()
            }
        });
    }

    Ok(parent_id.unwrap())
}
