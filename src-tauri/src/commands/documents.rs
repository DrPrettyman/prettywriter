use tauri::State;

use crate::db::AppDatabase;
use crate::models::{CreateDocumentInput, Document, DocumentSummary, UpdateDocumentInput};

#[tauri::command]
pub fn list_documents(db: State<'_, AppDatabase>) -> Result<Vec<DocumentSummary>, String> {
    let conn = db.conn.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, title, body, tags, category_id, created_at, updated_at
             FROM documents ORDER BY updated_at DESC",
        )
        .map_err(|e| e.to_string())?;

    let docs = stmt
        .query_map([], |row| {
            let body: String = row.get(2)?;
            let preview = body.lines().take(2).collect::<Vec<_>>().join(" ");
            let preview = if preview.len() > 120 {
                let end = preview.floor_char_boundary(120);
                format!("{}...", &preview[..end])
            } else {
                preview
            };
            let tags_json: String = row.get(3)?;
            let tags: Vec<String> =
                serde_json::from_str(&tags_json).unwrap_or_default();

            Ok(DocumentSummary {
                id: row.get(0)?,
                title: row.get(1)?,
                preview,
                tags,
                category_id: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(docs)
}

#[tauri::command]
pub fn get_document(id: i64, db: State<'_, AppDatabase>) -> Result<Document, String> {
    let conn = db.conn.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, title, body, tags, category_id, created_at, updated_at
             FROM documents WHERE id = ?1",
        )
        .map_err(|e| e.to_string())?;

    let doc = stmt
        .query_row([id], |row| {
            let tags_json: String = row.get(3)?;
            let tags: Vec<String> =
                serde_json::from_str(&tags_json).unwrap_or_default();

            Ok(Document {
                id: row.get(0)?,
                title: row.get(1)?,
                body: row.get(2)?,
                tags,
                category_id: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?;

    Ok(doc)
}

#[tauri::command]
pub fn create_document(
    input: CreateDocumentInput,
    db: State<'_, AppDatabase>,
) -> Result<Document, String> {
    let conn = db.conn.lock().unwrap();
    let title = input.title.unwrap_or_else(|| "Untitled".to_string());
    let body = input.body.unwrap_or_default();
    let tags = input.tags.unwrap_or_default();
    let tags_json = serde_json::to_string(&tags).map_err(|e| e.to_string())?;
    let category_id = input.category_id;

    conn.execute(
        "INSERT INTO documents (title, body, tags, category_id) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![title, body, tags_json, category_id],
    )
    .map_err(|e| e.to_string())?;

    let id = conn.last_insert_rowid();
    drop(conn);

    get_document(id, db)
}

#[tauri::command]
pub fn update_document(
    id: i64,
    input: UpdateDocumentInput,
    db: State<'_, AppDatabase>,
) -> Result<Document, String> {
    let conn = db.conn.lock().unwrap();

    if let Some(title) = &input.title {
        conn.execute(
            "UPDATE documents SET title = ?1, updated_at = datetime('now') WHERE id = ?2",
            rusqlite::params![title, id],
        )
        .map_err(|e| e.to_string())?;
    }

    if let Some(body) = &input.body {
        conn.execute(
            "UPDATE documents SET body = ?1, updated_at = datetime('now') WHERE id = ?2",
            rusqlite::params![body, id],
        )
        .map_err(|e| e.to_string())?;
    }

    if let Some(tags) = &input.tags {
        let tags_json = serde_json::to_string(tags).map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE documents SET tags = ?1, updated_at = datetime('now') WHERE id = ?2",
            rusqlite::params![tags_json, id],
        )
        .map_err(|e| e.to_string())?;
    }

    if let Some(category_id) = &input.category_id {
        conn.execute(
            "UPDATE documents SET category_id = ?1, updated_at = datetime('now') WHERE id = ?2",
            rusqlite::params![category_id, id],
        )
        .map_err(|e| e.to_string())?;
    }

    drop(conn);
    get_document(id, db)
}

#[tauri::command]
pub fn delete_document(id: i64, db: State<'_, AppDatabase>) -> Result<(), String> {
    let conn = db.conn.lock().unwrap();
    conn.execute("DELETE FROM documents WHERE id = ?1", [id])
        .map_err(|e| e.to_string())?;
    Ok(())
}
