use rusqlite::{Connection, TransactionBehavior};

use super::AppError;

pub const LATEST_SCHEMA_VERSION: i64 = 2;

pub fn run_migrations(connection: &mut Connection) -> Result<(), AppError> {
    let mut current_version: i64 =
        connection.pragma_query_value(None, "user_version", |row| row.get(0))?;

    if current_version > LATEST_SCHEMA_VERSION {
        return Err(AppError::UnsupportedSchema(current_version));
    }

    while current_version < LATEST_SCHEMA_VERSION {
        let next_version = current_version + 1;
        let migration_sql = match next_version {
            1 => include_str!("../../../migrations/0001_initial.sql"),
            2 => include_str!("../../../migrations/0002_tasks.sql"),
            _ => return Err(AppError::MissingMigration(next_version)),
        };

        let transaction =
            connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        transaction.execute_batch(migration_sql)?;
        transaction.pragma_update(None, "user_version", next_version)?;
        transaction.commit()?;

        current_version = next_version;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::database::open_connection;

    #[test]
    fn applies_all_migrations_and_is_idempotent() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("migration-test.sqlite");
        let mut connection = open_connection(&path).expect("open database");

        run_migrations(&mut connection).expect("first migration");
        run_migrations(&mut connection).expect("second migration");

        let version: i64 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("read schema version");
        let metadata_table_count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'app_metadata'",
                [],
                |row| row.get(0),
            )
            .expect("count metadata tables");
        let projects_table_count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'projects'",
                [],
                |row| row.get(0),
            )
            .expect("count projects table");
        let tasks_table_count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'tasks'",
                [],
                |row| row.get(0),
            )
            .expect("count tasks table");

        assert_eq!(version, LATEST_SCHEMA_VERSION);
        assert_eq!(metadata_table_count, 1);
        assert_eq!(projects_table_count, 1);
        assert_eq!(tasks_table_count, 1);
    }

    #[test]
    fn migrates_an_existing_v1_database_without_losing_metadata() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("existing-v1.sqlite");
        let mut connection = open_connection(&path).expect("open database");

        connection.execute_batch(include_str!("../../../migrations/0001_initial.sql"))
            .expect("apply original migration");
        connection.pragma_update(None, "user_version", 1_i64)
            .expect("mark database as v1");
        connection.execute(
            "INSERT INTO app_metadata (key, value, updated_at_epoch_seconds) VALUES ('preserve-me', 'yes', 1)",
            [],
        ).expect("insert existing metadata");

        run_migrations(&mut connection).expect("upgrade v1 to v2");

        let preserved_value: String = connection.query_row(
            "SELECT value FROM app_metadata WHERE key = 'preserve-me'",
            [],
            |row| row.get(0),
        ).expect("read preserved metadata");
        let version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("read schema version");

        assert_eq!(preserved_value, "yes");
        assert_eq!(version, 2);
    }

    #[test]
    fn rejects_a_database_from_a_newer_schema() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("future-schema.sqlite");
        let mut connection = open_connection(&path).expect("open database");
        connection
            .pragma_update(None, "user_version", LATEST_SCHEMA_VERSION + 1)
            .expect("set future schema");

        let result = run_migrations(&mut connection);

        assert!(matches!(
            result,
            Err(AppError::UnsupportedSchema(version))
                if version == LATEST_SCHEMA_VERSION + 1
        ));
    }
}
