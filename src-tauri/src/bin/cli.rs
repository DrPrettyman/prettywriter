//! PrettyWriter CLI — manage your writing database from the terminal.
//!
//! The CLI reads the same SQLite database as the PrettyWriter desktop app.
//! It locates the database by reading the app's config file, or you can
//! override the path with `--db-dir`.
//!
//! # Examples
//!
//! ```sh
//! pw categories                       # show the category tree
//! pw tags                             # list all tags with document counts
//! pw find "love poem"                 # search documents by title
//! pw find --tag draft                 # find all documents tagged "draft"
//! pw read 3                           # print document #3 to stdout
//! pw edit 3 --title "New Title"       # rename document #3
//! pw edit 3 --add-tag draft           # add the "draft" tag
//! pw edit 3 --remove-tag old          # remove the "old" tag
//! pw edit 3 --category poems/2026     # set category (creates path if needed)
//! pw edit 3 --clear-category          # remove category assignment
//! pw import notes/*.md                # import .txt/.md files into the database
//! pw import --category journal a.txt  # import and assign a category
//! ```

use clap::{Parser, Subcommand};
use rusqlite::Connection;
use std::path::PathBuf;
use std::process;

// ── Config (mirrors src/config.rs without depending on tauri) ──────────

#[derive(serde::Deserialize, Default)]
struct AppConfig {
    db_directory: Option<String>,
}

fn default_app_data_dir() -> PathBuf {
    dirs::data_dir()
        .expect("cannot resolve data directory")
        .join("com.prettywriter.app")
}

fn resolve_db_dir(override_dir: Option<PathBuf>) -> PathBuf {
    if let Some(d) = override_dir {
        return d;
    }
    let app_dir = default_app_data_dir();
    let config_path = app_dir.join("config.json");
    if let Ok(contents) = std::fs::read_to_string(&config_path) {
        if let Ok(cfg) = serde_json::from_str::<AppConfig>(&contents) {
            if let Some(dir) = cfg.db_directory {
                return PathBuf::from(dir);
            }
        }
    }
    app_dir
}

fn open_db(db_dir: &PathBuf) -> Connection {
    let db_path = db_dir.join("prettywriter.db");
    if !db_path.exists() {
        eprintln!("No database found at {}", db_path.display());
        eprintln!("Run the PrettyWriter app first, or use --db-dir to point elsewhere.");
        process::exit(1);
    }
    let conn = Connection::open(&db_path).unwrap_or_else(|e| {
        eprintln!("Failed to open database: {e}");
        process::exit(1);
    });
    conn.execute_batch("PRAGMA foreign_keys=ON;").ok();
    conn
}

// ── CLI definition ─────────────────────────────────────────────────────

/// PrettyWriter CLI — manage your writing database from the terminal.
#[derive(Parser)]
#[command(name = "pw", version, about, long_about = None)]
struct Cli {
    /// Override the database directory (default: reads from app config)
    #[arg(long, global = true)]
    db_dir: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Show the category tree
    #[command(alias = "cats")]
    Categories,

    /// List all tags with document counts
    Tags,

    /// Find documents by title or tag
    Find {
        /// Search term to match against document titles
        query: Option<String>,

        /// Filter by tag (exact match)
        #[arg(short, long)]
        tag: Option<String>,
    },

    /// Print a document's contents to stdout
    Read {
        /// Document ID
        id: i64,
    },

    /// Import .txt or .md files into the database
    ///
    /// Title is taken from the first line if it starts with #, otherwise from
    /// the filename. The file's creation date is preserved as the document's
    /// created_at timestamp.
    Import {
        /// Files to import (.txt or .md)
        #[arg(required = true)]
        files: Vec<PathBuf>,

        /// Assign all imported documents to this category path (e.g. "poems/2026")
        #[arg(long)]
        category: Option<String>,

        /// Tag to apply to all imported documents
        #[arg(long)]
        tag: Option<String>,
    },

    /// Edit a document's metadata (title, tags, category)
    Edit {
        /// Document ID
        id: i64,

        /// Set the document title
        #[arg(long)]
        title: Option<String>,

        /// Add a tag
        #[arg(long)]
        add_tag: Option<String>,

        /// Remove a tag
        #[arg(long)]
        remove_tag: Option<String>,

        /// Set category by path (e.g. "poems/2026/March") — creates missing nodes
        #[arg(long)]
        category: Option<String>,

        /// Remove category assignment
        #[arg(long)]
        clear_category: bool,
    },
}

// ── Command implementations ────────────────────────────────────────────

fn cmd_categories(conn: &Connection) {
    #[derive(Debug)]
    struct Cat {
        id: i64,
        name: String,
        parent_id: Option<i64>,
    }

    let mut stmt = conn
        .prepare("SELECT id, name, parent_id FROM categories ORDER BY name")
        .unwrap();

    let cats: Vec<Cat> = stmt
        .query_map([], |row| {
            Ok(Cat {
                id: row.get(0)?,
                name: row.get(1)?,
                parent_id: row.get(2)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    if cats.is_empty() {
        println!("No categories.");
        return;
    }

    fn print_tree(cats: &[Cat], parent_id: Option<i64>, indent: usize) {
        for cat in cats.iter().filter(|c| c.parent_id == parent_id) {
            let prefix = "  ".repeat(indent);
            // Count docs in this category
            println!("{prefix}{}/  (id: {})", cat.name, cat.id);
            print_tree(cats, Some(cat.id), indent + 1);
        }
    }

    print_tree(&cats, None, 0);
}

fn cmd_tags(conn: &Connection) {
    let mut stmt = conn
        .prepare("SELECT tags FROM documents WHERE tags != '[]'")
        .unwrap();

    let mut tag_counts: std::collections::BTreeMap<String, usize> =
        std::collections::BTreeMap::new();

    let rows: Vec<String> = stmt
        .query_map([], |row| row.get(0))
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    for tags_json in &rows {
        if let Ok(tags) = serde_json::from_str::<Vec<String>>(tags_json) {
            for tag in tags {
                *tag_counts.entry(tag).or_insert(0) += 1;
            }
        }
    }

    if tag_counts.is_empty() {
        println!("No tags.");
        return;
    }

    for (tag, count) in &tag_counts {
        let docs = if *count == 1 { "doc" } else { "docs" };
        println!("  {tag}  ({count} {docs})");
    }
}

fn cmd_find(conn: &Connection, query: Option<&str>, tag: Option<&str>) {
    let mut results: Vec<(i64, String, String, String)> = Vec::new();

    if let Some(tag_filter) = tag {
        // Search by tag — scan documents whose JSON tags array contains the tag
        let mut stmt = conn
            .prepare(
                "SELECT id, title, tags, updated_at FROM documents ORDER BY updated_at DESC",
            )
            .unwrap();

        let rows: Vec<(i64, String, String, String)> = stmt
            .query_map([], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();

        for (id, title, tags_json, updated) in rows {
            if let Ok(tags) = serde_json::from_str::<Vec<String>>(&tags_json) {
                if tags.iter().any(|t| t.eq_ignore_ascii_case(tag_filter)) {
                    let tag_str = tags.join(", ");
                    results.push((id, title, tag_str, updated));
                }
            }
        }
    } else if let Some(q) = query {
        let pattern = format!("%{q}%");
        let mut stmt = conn
            .prepare(
                "SELECT id, title, tags, updated_at FROM documents
                 WHERE title LIKE ?1 ORDER BY updated_at DESC",
            )
            .unwrap();

        results = stmt
            .query_map([&pattern], |row| {
                let tags_json: String = row.get(2)?;
                let tags: Vec<String> =
                    serde_json::from_str(&tags_json).unwrap_or_default();
                Ok((row.get(0)?, row.get(1)?, tags.join(", "), row.get(3)?))
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();
    } else {
        // No filter — list all
        let mut stmt = conn
            .prepare(
                "SELECT id, title, tags, updated_at FROM documents ORDER BY updated_at DESC",
            )
            .unwrap();

        results = stmt
            .query_map([], |row| {
                let tags_json: String = row.get(2)?;
                let tags: Vec<String> =
                    serde_json::from_str(&tags_json).unwrap_or_default();
                Ok((row.get(0)?, row.get(1)?, tags.join(", "), row.get(3)?))
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();
    }

    if results.is_empty() {
        println!("No documents found.");
        return;
    }

    for (id, title, tags, updated) in &results {
        let tag_part = if tags.is_empty() {
            String::new()
        } else {
            format!("  [{tags}]")
        };
        println!("  {id:>4}  {title}{tag_part}  ({updated})");
    }
    println!("\n{} document(s)", results.len());
}

fn cmd_read(conn: &Connection, id: i64) {
    let result: Result<(String, String, String, Option<i64>), _> = conn.query_row(
        "SELECT title, body, tags, category_id FROM documents WHERE id = ?1",
        [id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    );

    match result {
        Ok((title, body, tags_json, category_id)) => {
            let tags: Vec<String> =
                serde_json::from_str(&tags_json).unwrap_or_default();
            println!("# {title}");
            if !tags.is_empty() {
                println!("Tags: {}", tags.join(", "));
            }
            if let Some(cat_id) = category_id {
                let path = build_category_path(conn, cat_id);
                println!("Category: {path}");
            }
            println!("---");
            println!("{body}");
        }
        Err(_) => {
            eprintln!("Document {id} not found.");
            process::exit(1);
        }
    }
}

fn cmd_edit(
    conn: &Connection,
    id: i64,
    title: Option<&str>,
    add_tag: Option<&str>,
    remove_tag: Option<&str>,
    category: Option<&str>,
    clear_category: bool,
) {
    // Verify document exists
    let exists: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM documents WHERE id = ?1",
            [id],
            |row| row.get::<_, i64>(0),
        )
        .map(|c| c > 0)
        .unwrap_or(false);

    if !exists {
        eprintln!("Document {id} not found.");
        process::exit(1);
    }

    let mut changed = false;

    if let Some(new_title) = title {
        conn.execute(
            "UPDATE documents SET title = ?1, updated_at = datetime('now') WHERE id = ?2",
            rusqlite::params![new_title, id],
        )
        .unwrap();
        println!("Title → \"{new_title}\"");
        changed = true;
    }

    if add_tag.is_some() || remove_tag.is_some() {
        let tags_json: String = conn
            .query_row("SELECT tags FROM documents WHERE id = ?1", [id], |row| {
                row.get(0)
            })
            .unwrap();
        let mut tags: Vec<String> =
            serde_json::from_str(&tags_json).unwrap_or_default();

        if let Some(tag) = add_tag {
            if !tags.iter().any(|t| t == tag) {
                tags.push(tag.to_string());
                println!("Tag added: \"{tag}\"");
                changed = true;
            } else {
                println!("Tag \"{tag}\" already present.");
            }
        }

        if let Some(tag) = remove_tag {
            let before = tags.len();
            tags.retain(|t| t != tag);
            if tags.len() < before {
                println!("Tag removed: \"{tag}\"");
                changed = true;
            } else {
                println!("Tag \"{tag}\" not found on this document.");
            }
        }

        if changed {
            let new_json = serde_json::to_string(&tags).unwrap();
            conn.execute(
                "UPDATE documents SET tags = ?1, updated_at = datetime('now') WHERE id = ?2",
                rusqlite::params![new_json, id],
            )
            .unwrap();
        }
    }

    if let Some(cat_path) = category {
        let leaf_id = ensure_category_path(conn, cat_path);
        conn.execute(
            "UPDATE documents SET category_id = ?1, updated_at = datetime('now') WHERE id = ?2",
            rusqlite::params![leaf_id, id],
        )
        .unwrap();
        println!("Category → \"{cat_path}\"");
        changed = true;
    } else if clear_category {
        conn.execute(
            "UPDATE documents SET category_id = NULL, updated_at = datetime('now') WHERE id = ?1",
            rusqlite::params![id],
        )
        .unwrap();
        println!("Category cleared.");
        changed = true;
    }

    if !changed {
        println!("Nothing to change. Use --help to see edit options.");
    }
}

fn cmd_import(conn: &Connection, files: &[PathBuf], category: Option<&str>, tag: Option<&str>) {
    let category_id = category.map(|path| ensure_category_path(conn, path));
    let tags_json = match tag {
        Some(t) => serde_json::to_string(&vec![t]).unwrap(),
        None => "[]".to_string(),
    };

    let mut count = 0u32;
    let mut skipped = 0u32;

    for path in files {
        // Validate extension
        let ext = path
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if ext != "txt" && ext != "md" {
            eprintln!("  Skipping {} (not .txt or .md)", path.display());
            skipped += 1;
            continue;
        }

        let body = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("  Failed to read {}: {e}", path.display());
                skipped += 1;
                continue;
            }
        };

        // Title: first line if it starts with #, otherwise filename minus extension
        let first_line_is_heading = body.lines().next().map_or(false, |l| l.starts_with('#'));
        let title = if first_line_is_heading {
            body.lines()
                .next()
                .unwrap()
                .trim_start_matches('#')
                .trim()
                .to_string()
        } else {
            path.file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "Untitled".to_string())
        };

        // Strip heading line from body if used as title
        let body = if first_line_is_heading {
            body.lines()
                .skip(1)
                .collect::<Vec<_>>()
                .join("\n")
                .trim_start_matches('\n')
                .to_string()
        } else {
            body
        };

        // File creation date
        let created_at = std::fs::metadata(path)
            .ok()
            .and_then(|m| m.created().ok())
            .map(|t| {
                let secs = t
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs() as i64;
                let days = secs / 86400;
                let rem = secs % 86400;
                let (y, m, d) = days_to_ymd(days);
                format!(
                    "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}",
                    rem / 3600,
                    (rem % 3600) / 60,
                    rem % 60
                )
            });

        if let Some(ref ts) = created_at {
            conn.execute(
                "INSERT INTO documents (title, body, tags, category_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
                rusqlite::params![title, body, tags_json, category_id, ts],
            )
            .unwrap();
        } else {
            conn.execute(
                "INSERT INTO documents (title, body, tags, category_id) VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![title, body, tags_json, category_id],
            )
            .unwrap();
        }

        println!("  Imported: {title}");
        count += 1;
    }

    println!("\n{count} imported, {skipped} skipped.");
}

/// Convert days since Unix epoch to (year, month, day).
fn days_to_ymd(days: i64) -> (i64, i64, i64) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}

// ── Helpers ────────────────────────────────────────────────────────────

fn build_category_path(conn: &Connection, category_id: i64) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut current_id = Some(category_id);

    while let Some(cid) = current_id {
        let result: Result<(String, Option<i64>), _> = conn.query_row(
            "SELECT name, parent_id FROM categories WHERE id = ?1",
            [cid],
            |row| Ok((row.get(0)?, row.get(1)?)),
        );
        match result {
            Ok((name, parent_id)) => {
                parts.push(name);
                current_id = parent_id;
            }
            Err(_) => break,
        }
    }

    parts.reverse();
    parts.join("/")
}

fn ensure_category_path(conn: &Connection, path: &str) -> i64 {
    let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    if parts.is_empty() {
        eprintln!("Empty category path.");
        process::exit(1);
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
                .unwrap();
                conn.last_insert_rowid()
            }
        });
    }

    parent_id.unwrap()
}

// ── Main ───────────────────────────────────────────────────────────────

fn main() {
    let cli = Cli::parse();
    let db_dir = resolve_db_dir(cli.db_dir);
    let conn = open_db(&db_dir);

    match &cli.command {
        Commands::Categories => cmd_categories(&conn),
        Commands::Tags => cmd_tags(&conn),
        Commands::Find { query, tag } => {
            cmd_find(&conn, query.as_deref(), tag.as_deref())
        }
        Commands::Read { id } => cmd_read(&conn, *id),
        Commands::Import {
            files,
            category,
            tag,
        } => cmd_import(&conn, files, category.as_deref(), tag.as_deref()),
        Commands::Edit {
            id,
            title,
            add_tag,
            remove_tag,
            category,
            clear_category,
        } => cmd_edit(
            &conn,
            *id,
            title.as_deref(),
            add_tag.as_deref(),
            remove_tag.as_deref(),
            category.as_deref(),
            *clear_category,
        ),
    }
}
