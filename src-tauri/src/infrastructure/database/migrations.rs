use rusqlite::{Connection, TransactionBehavior};

use super::AppError;

pub const LATEST_SCHEMA_VERSION: i64 = 1;

pub fn run_migrations(connection: &mut Connection) -> Result<(), AppError> {
    let current_version: i64 =
        connection.pragma_query_value(None, "user_version", |row| row.get(0))?;

    if current_version > LATEST_SCHEMA_VERSION {
        return Err(AppError::UnsupportedSchema(current_version));
    }

    if current_version < 1 {
        let transaction =
            connection.transaction_with_behavior(TransactionBehavior::Immediate)?;

        transaction.execute_batch(include_str!("../../../migrations/0001_initial.sql"))?;
        transaction.pragma_update(None, "user_version", 1_i64)?;
        transaction.commit()?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::database::open_connection;

    #[test]
    fn applies_initial_migration_and_is_idempotent() {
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

        assert_eq!(version, LATEST_SCHEMA_VERSION);
        assert_eq!(metadata_table_count, 1);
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
