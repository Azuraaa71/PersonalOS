use std::path::Path;

use serde::Serialize;

use crate::infrastructure::database::repository;
use crate::infrastructure::database::AppError;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatusDto {
    pub app_version: String,
    pub database_path: String,
    pub schema_version: i64,
    pub last_started_at_epoch_seconds: i64,
}

pub fn get_app_status(database_path: &Path) -> Result<AppStatusDto, AppError> {
    let status = repository::touch_and_read_status(database_path, env!("CARGO_PKG_VERSION"))?;

    Ok(AppStatusDto {
        app_version: status.app_version,
        database_path: status.database_path,
        schema_version: status.schema_version,
        last_started_at_epoch_seconds: status.last_started_at_epoch_seconds,
    })
}
