use crate::{
    application::app_service::{self, AppStatusDto},
    state::AppState,
};

#[tauri::command]
pub fn get_app_status(
    state: tauri::State<'_, AppState>,
) -> Result<AppStatusDto, String> {
    app_service::get_app_status(&state.database_path)
        .map_err(|error| error.to_user_message())
}
