use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use rusqlite::params;

use super::{connection::open_connection, AppError};

pub struct AppStatusRecord {
    pub app_version: String,
    pub database_path: String,
    pub schema_version: i64,
    pub last_started_at_epoch_seconds: i64,
}

pub fn touch_and_read_status(
    database_path: &Path,
    app_version: &str,
) -> Result<AppStatusRecord, AppError> {
    let connection = open_connection(database_path)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    connection.execute(
        "INSERT INTO app_metadata (key, value, updated_at_epoch_seconds)
         VALUES ('last_started_at_epoch_seconds', ?1, ?2)
         ON CONFLICT(key) DO UPDATE SET
           value = excluded.value,
           updated_at_epoch_seconds = excluded.updated_at_epoch_seconds",
        params![now.to_string(), now],
    )?;

    let schema_version: i64 =
        connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let last_started_at: String = connection.query_row(
        "SELECT value FROM app_metadata WHERE key = 'last_started_at_epoch_seconds'",
        [],
        |row| row.get(0),
    )?;

    Ok(AppStatusRecord {
        app_version: app_version.to_string(),
        database_path: database_path.to_string_lossy().into_owned(),
        schema_version,
        last_started_at_epoch_seconds: last_started_at.parse().unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::database::{open_connection, run_migrations};

    #[test]
    fn status_command_path_updates_and_reads_metadata() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("status-test.sqlite");
        let mut connection = open_connection(&path).expect("open database");
        run_migrations(&mut connection).expect("run migrations");
        drop(connection);

        let status = touch_and_read_status(&path, "0.1.0").expect("read app status");

        assert_eq!(status.app_version, "0.1.0");
        assert_eq!(status.schema_version, 1);
        assert!(status.last_started_at_epoch_seconds > 0);
        assert_eq!(status.database_path, path.to_string_lossy().into_owned());
    }
}
