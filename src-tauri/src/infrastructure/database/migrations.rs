use rusqlite::{Connection, TransactionBehavior};

use super::AppError;

pub const LATEST_SCHEMA_VERSION: i64 = 2;

pub fn run_migrations(connection: &mut Connection) -> Result<(), AppError> {
    let mut current_version: i64 =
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
        current_version = 1;
    }

    if current_version < 2 {
        let transaction =
            connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        transaction.execute_batch(include_str!("../../../migrations/0002_tasks.sql"))?;
        transaction.pragma_update(None, "user_version", 2_i64)?;
        transaction.commit()?;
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
    fn upgrades_an_existing_v1_database_without_losing_metadata() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("existing-v1.sqlite");
        let mut connection = open_connection(&path).expect("open database");
        connection
            .execute_batch(include_str!("../../../migrations/0001_initial.sql"))
            .expect("apply v1 schema");
        connection
            .pragma_update(None, "user_version", 1_i64)
            .expect("mark v1 schema");
        connection
            .execute(
                "INSERT INTO app_metadata (key, value, updated_at_epoch_seconds) VALUES ('preserve-me', 'yes', 1)",
                [],
            )
            .expect("insert existing metadata");

        run_migrations(&mut connection).expect("upgrade to v2");

        let preserved_value: String = connection
            .query_row(
                "SELECT value FROM app_metadata WHERE key = 'preserve-me'",
                [],
                |row| row.get(0),
            )
            .expect("read preserved metadata");
        let version: i64 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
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

    #[test]
    fn project_archive_preserves_tasks_and_foreign_key_blocks_hard_delete() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("project-archive.sqlite");
        let mut connection = open_connection(&path).expect("open database");
        run_migrations(&mut connection).expect("run migrations");

        connection
            .execute(
                "INSERT INTO projects (name) VALUES ('Project A')",
                [],
            )
            .expect("insert project");
        connection
            .execute(
                "INSERT INTO tasks (project_id, title) VALUES (1, 'Task A')",
                [],
            )
            .expect("insert task");
        connection
            .execute(
                "UPDATE projects SET status = 'archived', archived_at = '2026-12-29T00:00:00Z' WHERE id = 1",
                [],
            )
            .expect("archive project");

        let task_count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM tasks WHERE project_id = 1",
                [],
                |row| row.get(0),
            )
            .expect("count retained tasks");
        let delete_result = connection.execute("DELETE FROM projects WHERE id = 1", []);

        assert_eq!(task_count, 1);
        assert!(delete_result.is_err());
    }

    #[test]
    fn task_constraints_reject_invalid_status_priority_and_blank_title() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("task-constraints.sqlite");
        let mut connection = open_connection(&path).expect("open database");
        run_migrations(&mut connection).expect("run migrations");

        let invalid_status = connection.execute(
            "INSERT INTO tasks (title, status) VALUES ('Task', 'blocked')",
            [],
        );
        let invalid_priority = connection.execute(
            "INSERT INTO tasks (title, priority) VALUES ('Task', 'urgent')",
            [],
        );
        let blank_title = connection.execute(
            "INSERT INTO tasks (title) VALUES ('   ')",
            [],
        );
        let completed_without_timestamp = connection.execute(
            "INSERT INTO tasks (title, status) VALUES ('Task', 'completed')",
            [],
        );

        assert!(invalid_status.is_err());
        assert!(invalid_priority.is_err());
        assert!(blank_title.is_err());
        assert!(completed_without_timestamp.is_err());
    }
}
