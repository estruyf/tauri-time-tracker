mod commands;
mod db;
mod tracker;

use tracker::TrackerState;
use std::path::PathBuf;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir().expect("failed to get app data dir");
            std::fs::create_dir_all(&app_data_dir).expect("failed to create app data dir");
            
            let db_path = app_data_dir.join("timetracker.db");
            
            // Initialize database
            let db_pool = tauri::async_runtime::block_on(async {
                db::init_db(db_path).await.expect("failed to initialize database")
            });
            
            let tracker_state = TrackerState::new(db_pool);
            app.manage(tracker_state);
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::is_tracking,
            commands::start_tracking,
            commands::stop_tracking,
            commands::list_sessions_for_date,
            commands::daily_summary_for_date,
            commands::list_projects,
            commands::create_project,
            commands::list_customers,
            commands::create_customer,
            commands::assign_session,
            commands::add_excluded_app,
            commands::list_excluded_apps,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
