use rusqlite::Row;

use crate::{
    application::tasks::ports::{RepositoryEntity, RepositoryError},
    domain::tasks::{DateOnly, Project, ProjectStatus, Task, TaskPriority, TaskStatus},
};

fn read_field<T: rusqlite::types::FromSql>(
    row: &Row<'_>,
    index: usize,
    field: &str,
    entity: RepositoryEntity,
) -> Result<T, RepositoryError> {
    row.get(index)
        .map_err(|error| RepositoryError::InvalidStoredData {
            entity,
            reason: format!("Could not read field '{field}': {error}"),
        })
}

fn parse_date(
    value: Option<String>,
    field: &str,
    entity: RepositoryEntity,
) -> Result<Option<DateOnly>, RepositoryError> {
    value
        .map(|value| {
            DateOnly::parse(value.clone()).map_err(|error| RepositoryError::InvalidStoredData {
                entity,
                reason: format!("Invalid stored date in '{field}': {error}"),
            })
        })
        .transpose()
}

fn parse_project_status(value: &str) -> Result<ProjectStatus, RepositoryError> {
    match value {
        "active" => Ok(ProjectStatus::Active),
        "completed" => Ok(ProjectStatus::Completed),
        "archived" => Ok(ProjectStatus::Archived),
        _ => Err(RepositoryError::InvalidStoredData {
            entity: RepositoryEntity::Project,
            reason: format!("Unknown project status: '{value}'"),
        }),
    }
}

fn parse_task_status(value: &str) -> Result<TaskStatus, RepositoryError> {
    match value {
        "todo" => Ok(TaskStatus::Todo),
        "in_progress" => Ok(TaskStatus::InProgress),
        "completed" => Ok(TaskStatus::Completed),
        _ => Err(RepositoryError::InvalidStoredData {
            entity: RepositoryEntity::Task,
            reason: format!("Unknown task status: '{value}'"),
        }),
    }
}

fn parse_task_priority(value: &str) -> Result<TaskPriority, RepositoryError> {
    match value {
        "low" => Ok(TaskPriority::Low),
        "medium" => Ok(TaskPriority::Medium),
        "high" => Ok(TaskPriority::High),
        _ => Err(RepositoryError::InvalidStoredData {
            entity: RepositoryEntity::Task,
            reason: format!("Unknown task priority: '{value}'"),
        }),
    }
}

pub(super) fn map_project_row(row: &Row<'_>) -> Result<Project, RepositoryError> {
    let entity = RepositoryEntity::Project;

    let status_raw: String = read_field(row, 3, "status", entity)?;

    let project = Project {
        id: read_field(row, 0, "id", entity)?,
        name: read_field(row, 1, "name", entity)?,
        description: read_field(row, 2, "description", entity)?,
        status: parse_project_status(&status_raw)?,
        start_date: parse_date(
            read_field(row, 4, "start_date", entity)?,
            "start_date",
            entity,
        )?,
        due_date: parse_date(read_field(row, 5, "due_date", entity)?, "due_date", entity)?,
        archived_at: read_field(row, 6, "archived_at", entity)?,
        created_at: read_field(row, 7, "created_at", entity)?,
        updated_at: read_field(row, 8, "updated_at", entity)?,
    };

    project
        .validate()
        .map_err(|error| RepositoryError::InvalidStoredData {
            entity,
            reason: error.to_string(),
        })?;

    Ok(project)
}

pub(super) fn map_task_row(row: &Row<'_>) -> Result<Task, RepositoryError> {
    let entity = RepositoryEntity::Task;

    let status_raw: String = read_field(row, 4, "status", entity)?;
    let priority_raw: String = read_field(row, 5, "priority", entity)?;

    let task = Task {
        id: read_field(row, 0, "id", entity)?,
        project_id: read_field(row, 1, "project_id", entity)?,
        title: read_field(row, 2, "title", entity)?,
        description: read_field(row, 3, "description", entity)?,
        status: parse_task_status(&status_raw)?,
        priority: parse_task_priority(&priority_raw)?,
        due_date: parse_date(read_field(row, 6, "due_date", entity)?, "due_date", entity)?,
        completed_at: read_field(row, 7, "completed_at", entity)?,
        archived_at: read_field(row, 8, "archived_at", entity)?,
        created_at: read_field(row, 9, "created_at", entity)?,
        updated_at: read_field(row, 10, "updated_at", entity)?,
    };

    task.validate()
        .map_err(|error| RepositoryError::InvalidStoredData {
            entity,
            reason: error.to_string(),
        })?;

    Ok(task)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::{params, Connection};

    fn map_project(
        connection: &Connection,
        status: &str,
        start_date: Option<&str>,
        archived_at: Option<&str>,
    ) -> Result<Project, RepositoryError> {
        let mut statement = connection
            .prepare(
                "SELECT
                    1,
                    'PersonalOS',
                    NULL,
                    ?1,
                    ?2,
                    NULL,
                    ?3,
                    '2026-12-29T09:00:00Z',
                    '2026-12-29T09:00:00Z'",
            )
            .expect("prepare project query");

        let mut rows = statement
            .query(params![status, start_date, archived_at])
            .expect("execute project query");

        let row = rows
            .next()
            .expect("read project row")
            .expect("project row should exist");

        map_project_row(&row)
    }

    fn map_task(
        connection: &Connection,
        status: &str,
        priority: &str,
        due_date: Option<&str>,
        completed_at: Option<&str>,
    ) -> Result<Task, RepositoryError> {
        let mut statement = connection
            .prepare(
                "SELECT
                    1,
                    NULL,
                    'Prepare milestone',
                    NULL,
                    ?1,
                    ?2,
                    ?3,
                    ?4,
                    NULL,
                    '2026-12-29T09:00:00Z',
                    '2026-12-29T09:00:00Z'",
            )
            .expect("prepare task query");

        let mut rows = statement
            .query(params![status, priority, due_date, completed_at])
            .expect("execute task query");

        let row = rows
            .next()
            .expect("read task row")
            .expect("task row should exist");

        map_task_row(&row)
    }

    #[test]
    fn maps_valid_project_row() {
        let connection = Connection::open_in_memory().expect("open database");

        let project = map_project(&connection, "active", Some("2026-12-01"), None)
            .expect("map valid project");

        assert_eq!(project.id, 1);
        assert_eq!(project.name, "PersonalOS");
        assert_eq!(project.status, ProjectStatus::Active);
        assert_eq!(
            project.start_date.as_ref().map(DateOnly::as_str),
            Some("2026-12-01")
        );
    }

    #[test]
    fn maps_valid_task_row() {
        let connection = Connection::open_in_memory().expect("open database");

        let task = map_task(&connection, "todo", "high", Some("2026-12-31"), None)
            .expect("map valid task");

        assert_eq!(task.id, 1);
        assert_eq!(task.title, "Prepare milestone");
        assert_eq!(task.status, TaskStatus::Todo);
        assert_eq!(task.priority, TaskPriority::High);
        assert!(task.project_id.is_none());
    }

    #[test]
    fn rejects_unknown_project_status() {
        let connection = Connection::open_in_memory().expect("open database");

        let result = map_project(&connection, "unknown", None, None);

        assert!(matches!(
            result,
            Err(RepositoryError::InvalidStoredData {
                entity: RepositoryEntity::Project,
                ..
            })
        ));
    }

    #[test]
    fn rejects_unknown_task_status_and_priority() {
        let connection = Connection::open_in_memory().expect("open database");

        let invalid_status = map_task(&connection, "blocked", "high", None, None);

        assert!(matches!(
            invalid_status,
            Err(RepositoryError::InvalidStoredData {
                entity: RepositoryEntity::Task,
                ..
            })
        ));

        let invalid_priority = map_task(&connection, "todo", "urgent", None, None);

        assert!(matches!(
            invalid_priority,
            Err(RepositoryError::InvalidStoredData {
                entity: RepositoryEntity::Task,
                ..
            })
        ));
    }

    #[test]
    fn rejects_invalid_stored_dates() {
        let connection = Connection::open_in_memory().expect("open database");

        let result = map_task(&connection, "todo", "medium", Some("2026-02-30"), None);

        assert!(matches!(
            result,
            Err(RepositoryError::InvalidStoredData {
                entity: RepositoryEntity::Task,
                ..
            })
        ));
    }

    #[test]
    fn rejects_invalid_project_and_task_invariants() {
        let connection = Connection::open_in_memory().expect("open database");

        let invalid_project = map_project(&connection, "archived", None, None);

        assert!(matches!(
            invalid_project,
            Err(RepositoryError::InvalidStoredData {
                entity: RepositoryEntity::Project,
                ..
            })
        ));

        let invalid_task = map_task(&connection, "completed", "medium", None, None);

        assert!(matches!(
            invalid_task,
            Err(RepositoryError::InvalidStoredData {
                entity: RepositoryEntity::Task,
                ..
            })
        ));
    }
}
