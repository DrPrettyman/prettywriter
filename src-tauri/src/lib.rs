mod commands;
pub mod config;
pub mod db;
pub mod errors;
pub mod import;
pub mod models;

use config::AppConfig;
use db::AppDatabase;
use tauri::menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem, SubmenuBuilder};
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

            let import_folder = MenuItemBuilder::with_id("import_folder", "Import Folder…")
                .accelerator("CmdOrCtrl+Shift+I")
                .build(app)?;

            let change_db = MenuItemBuilder::with_id("change_db_location", "Change Database Location…")
                .build(app)?;

            let file_menu = SubmenuBuilder::new(app, "File")
                .item(&import_docs)
                .item(&import_folder)
                .separator()
                .item(&change_db)
                .build()?;

            let edit_menu = SubmenuBuilder::new(app, "Edit")
                .item(&PredefinedMenuItem::undo(app, None)?)
                .item(&PredefinedMenuItem::redo(app, None)?)
                .separator()
                .item(&PredefinedMenuItem::cut(app, None)?)
                .item(&PredefinedMenuItem::copy(app, None)?)
                .item(&PredefinedMenuItem::paste(app, None)?)
                .item(&PredefinedMenuItem::select_all(app, None)?)
                .build()?;

            let menu = MenuBuilder::new(app)
                .item(&file_menu)
                .item(&edit_menu)
                .build()?;

            app.set_menu(menu)?;

            app.on_menu_event(move |app, event| {
                if event.id() == "import_documents" {
                    let app_handle = app.clone();
                    tauri_plugin_dialog::DialogExt::dialog(&app_handle)
                        .file()
                        .set_title("Import text documents")
                        .add_filter("Documents", &["txt", "md", "docx"])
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

                                let data = match import::parse_file(&path) {
                                    Ok(d) => d,
                                    Err(e) => {
                                        eprintln!("Failed to read {}: {e}", path.display());
                                        continue;
                                    }
                                };

                                import::insert_document(&conn, &data, None, "[]");
                                count += 1;
                            }

                            drop(conn);

                            if count > 0 {
                                app_handle.emit("documents-changed", count).ok();
                            }
                        });
                } else if event.id() == "import_folder" {
                    let app_handle = app.clone();
                    tauri_plugin_dialog::DialogExt::dialog(&app_handle)
                        .file()
                        .set_title("Import folder of documents")
                        .pick_folder(move |folder| {
                            let folder = match folder {
                                Some(f) => f,
                                None => return,
                            };
                            let root_path = match folder.into_path() {
                                Ok(p) => p,
                                Err(_) => return,
                            };

                            let db = app_handle.state::<AppDatabase>();
                            let conn = db.conn.lock().unwrap();

                            let root_name = root_path.file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_else(|| "Imported".to_string());

                            let files = import::collect_files_from_dir(&root_path);
                            let mut count = 0u32;

                            for (file_path, sub_category) in &files {
                                let data = match import::parse_file(file_path) {
                                    Ok(d) => d,
                                    Err(e) => {
                                        eprintln!("Failed to read {}: {e}", file_path.display());
                                        continue;
                                    }
                                };

                                // Folder name is always the top-level category
                                let cat_path = match sub_category {
                                    Some(sub) => format!("{root_name}/{sub}"),
                                    None => root_name.clone(),
                                };

                                let category_id = db::ensure_category_path(&conn, &cat_path)
                                    .map_err(|e| {
                                        eprintln!("Failed to create category '{cat_path}': {e}");
                                        e
                                    })
                                    .ok();

                                import::insert_document(&conn, &data, category_id, "[]");
                                count += 1;
                            }

                            drop(conn);

                            if count > 0 {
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
