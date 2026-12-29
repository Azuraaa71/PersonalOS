use std::{path::Path, time::Duration};

use rusqlite::Connection;

use super::AppError;

pub fn open_connection(path: &Path) -> Result<Connection, AppError> {
    let connection = Connection::open(path)?;
    connection.busy_timeout(Duration::from_secs(5))?;
    connection.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;",
    )?;

    Ok(connection)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enables_foreign_key_enforcement_on_each_connection() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("foreign-keys.sqlite");
        let connection = open_connection(&path).expect("open database");

        let foreign_keys_enabled: i64 = connection
            .pragma_query_value(None, "foreign_keys", |row| row.get(0))
            .expect("read foreign key setting");

        assert_eq!(foreign_keys_enabled, 1);
    }
}
