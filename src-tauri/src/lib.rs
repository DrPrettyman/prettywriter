mod commands;
mod config;
mod db;
mod errors;
mod models;

use config::AppConfig;
use db::AppDatabase;
use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::{Emitter, Manager};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data dir");

            let cfg = AppConfig::load(&app_data_dir);
            let db_dir = cfg.db_dir(&app_data_dir);

            let database =
                AppDatabase::open(&db_dir).expect("failed to initialize database");
            app.manage(database);

            // Store app data dir path for config access later
            app.manage(AppDataDir(app_data_dir));

            // Build native menu
            let import_docs = MenuItemBuilder::with_id("import_documents", "Import Documents…")
                .accelerator("CmdOrCtrl+I")
                .build(app)?;

            let change_db = MenuItemBuilder::with_id("change_db_location", "Change Database Location…")
                .build(app)?;

            let file_menu = SubmenuBuilder::new(app, "File")
                .item(&import_docs)
                .separator()
                .item(&change_db)
                .build()?;

            let menu = MenuBuilder::new(app)
                .item(&file_menu)
                .build()?;

            app.set_menu(menu)?;

            app.on_menu_event(move |app, event| {
                if event.id() == "import_documents" {
                    let app_handle = app.clone();
                    tauri_plugin_dialog::DialogExt::dialog(&app_handle)
                        .file()
                        .set_title("Import text documents")
                        .add_filter("Text files", &["txt", "md"])
                        .pick_files(move |files| {
                            let files = match files {
                                Some(f) => f,
                                None => return,
                            };

                            let db = app_handle.state::<AppDatabase>();
                            let conn = db.conn.lock().unwrap();
                            let mut count = 0u32;

                            for file_path in files {
                                let path = match file_path.into_path() {
                                    Ok(p) => p,
                                    Err(_) => continue,
                                };

                                let body = match std::fs::read_to_string(&path) {
                                    Ok(s) => s,
                                    Err(e) => {
                                        eprintln!("Failed to read {}: {e}", path.display());
                                        continue;
                                    }
                                };

                                // Title: first line if it starts with #, otherwise filename minus extension
                                let title = body
                                    .lines()
                                    .next()
                                    .filter(|line| line.starts_with('#'))
                                    .map(|line| line.trim_start_matches('#').trim().to_string())
                                    .unwrap_or_else(|| {
                                        path.file_stem()
                                            .map(|s| s.to_string_lossy().to_string())
                                            .unwrap_or_else(|| "Untitled".to_string())
                                    });

                                // Strip the heading line from body if we used it as title
                                let body = if body.lines().next().map_or(false, |l| l.starts_with('#')) {
                                    body.lines().skip(1).collect::<Vec<_>>().join("\n").trim_start_matches('\n').to_string()
                                } else {
                                    body
                                };

                                // File created date → SQLite datetime string
                                let created_at = std::fs::metadata(&path)
                                    .ok()
                                    .and_then(|m| m.created().ok())
                                    .map(|t| {
                                        let duration = t.duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
                                        let secs = duration.as_secs() as i64;
                                        // Manual UTC conversion: days since epoch, then h/m/s
                                        let days = secs / 86400;
                                        let rem = secs % 86400;
                                        let hours = rem / 3600;
                                        let mins = (rem % 3600) / 60;
                                        let s = rem % 60;
                                        // Days to Y-M-D (civil calendar from Unix epoch 1970-01-01)
                                        let (y, m, d) = days_to_ymd(days);
                                        format!("{y:04}-{m:02}-{d:02} {hours:02}:{mins:02}:{s:02}")
                                    });

                                let created = created_at.as_deref().unwrap_or("datetime('now')");

                                if created_at.is_some() {
                                    conn.execute(
                                        "INSERT INTO documents (title, body, tags, created_at, updated_at) VALUES (?1, ?2, '[]', ?3, ?3)",
                                        rusqlite::params![title, body, created],
                                    ).ok();
                                } else {
                                    conn.execute(
                                        "INSERT INTO documents (title, body, tags) VALUES (?1, ?2, '[]')",
                                        rusqlite::params![title, body],
                                    ).ok();
                                }

                                count += 1;
                            }

                            drop(conn);

                            if count > 0 {
                                // Tell the frontend to refresh
                                app_handle.emit("documents-changed", count).ok();
                            }
                        });
                } else if event.id() == "change_db_location" {
                    let app_handle = app.clone();
                    tauri_plugin_dialog::DialogExt::dialog(&app_handle)
                        .file()
                        .set_title("Choose database folder")
                        .pick_folder(move |folder| {
                            if let Some(folder) = folder {
                                let path = match folder.into_path() {
                                    Ok(p) => p,
                                    Err(e) => {
                                        eprintln!("Invalid path: {e}");
                                        return;
                                    }
                                };
                                let db = app_handle.state::<AppDatabase>();
                                let app_dir = app_handle.state::<AppDataDir>();

                                if let Err(e) = db.relocate(&path) {
                                    eprintln!("Failed to relocate database: {e}");
                                    return;
                                }

                                let mut cfg = AppConfig::load(&app_dir.0);
                                cfg.db_directory = Some(path.to_string_lossy().to_string());
                                if let Err(e) = cfg.save(&app_dir.0) {
                                    eprintln!("Failed to save config: {e}");
                                }
                            }
                        });
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::documents::list_documents,
            commands::documents::get_document,
            commands::documents::create_document,
            commands::documents::update_document,
            commands::documents::delete_document,
            commands::categories::list_categories,
            commands::categories::create_category,
            commands::categories::delete_category,
            commands::categories::ensure_category_path,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Wrapper to store the default app data dir in Tauri state.
struct AppDataDir(std::path::PathBuf);

/// Convert days since Unix epoch to (year, month, day).
fn days_to_ymd(days: i64) -> (i64, i64, i64) {
    // Algorithm from http://howardhinnant.github.io/date_algorithms.html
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
