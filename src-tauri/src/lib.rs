mod commands;
mod config;
mod db;
mod errors;
mod models;

use config::AppConfig;
use db::AppDatabase;
use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::Manager;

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
            let change_db = MenuItemBuilder::with_id("change_db_location", "Change Database Location…")
                .build(app)?;

            let file_menu = SubmenuBuilder::new(app, "File")
                .item(&change_db)
                .build()?;

            let menu = MenuBuilder::new(app)
                .item(&file_menu)
                .build()?;

            app.set_menu(menu)?;

            app.on_menu_event(move |app, event| {
                if event.id() == "change_db_location" {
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
