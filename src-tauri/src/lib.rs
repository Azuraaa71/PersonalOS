mod application;
mod commands;
mod domain;
mod infrastructure;
mod state;

use infrastructure::database::{open_connection, run_migrations};
use state::AppState;
use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data_dir)?;

            let database_path = app_data_dir.join("personalos.sqlite3");
            let mut connection = open_connection(&database_path)?;
            run_migrations(&mut connection)?;

            app.manage(AppState::new(database_path));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::get_app_status
        ])
        .run(tauri::generate_context!())
        .expect("error while running PersonalOS");
}
