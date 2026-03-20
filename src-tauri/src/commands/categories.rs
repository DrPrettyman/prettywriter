use tauri::State;

use crate::db::AppDatabase;
use crate::models::Category;

#[tauri::command]
pub fn list_categories(db: State<'_, AppDatabase>) -> Result<Vec<Category>, String> {
    let conn = db.conn.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT id, name, parent_id, created_at FROM categories ORDER BY name")
        .map_err(|e| e.to_string())?;

    let cats = stmt
        .query_map([], |row| {
            Ok(Category {
                id: row.get(0)?,
                name: row.get(1)?,
                parent_id: row.get(2)?,
                created_at: row.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(cats)
}

#[tauri::command]
pub fn create_category(
    name: String,
    parent_id: Option<i64>,
    db: State<'_, AppDatabase>,
) -> Result<Category, String> {
    let conn = db.conn.lock().unwrap();
    conn.execute(
        "INSERT INTO categories (name, parent_id) VALUES (?1, ?2)",
        rusqlite::params![name, parent_id],
    )
    .map_err(|e| e.to_string())?;

    let id = conn.last_insert_rowid();
    let mut stmt = conn
        .prepare("SELECT id, name, parent_id, created_at FROM categories WHERE id = ?1")
        .map_err(|e| e.to_string())?;

    let cat = stmt
        .query_row([id], |row| {
            Ok(Category {
                id: row.get(0)?,
                name: row.get(1)?,
                parent_id: row.get(2)?,
                created_at: row.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?;

    Ok(cat)
}

#[tauri::command]
pub fn delete_category(id: i64, db: State<'_, AppDatabase>) -> Result<(), String> {
    let conn = db.conn.lock().unwrap();
    conn.execute("DELETE FROM categories WHERE id = ?1", [id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Accepts a path like "poems/2026/March" and creates any missing nodes,
/// returning the leaf category ID.
#[tauri::command]
pub fn ensure_category_path(path: String, db: State<'_, AppDatabase>) -> Result<i64, String> {
    let conn = db.conn.lock().unwrap();
    let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();

    if parts.is_empty() {
        return Err("Empty category path".to_string());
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
                )
                .map_err(|e| e.to_string())?;
                conn.last_insert_rowid()
            }
        });
    }

    Ok(parent_id.unwrap())
}
