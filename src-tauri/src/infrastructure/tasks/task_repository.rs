use std::path::{Path, PathBuf};

use rusqlite::{params, types::Value, TransactionBehavior};

use crate::{
    application::tasks::{
        dto::{CreateTaskInput, TaskFilter, TaskProjectFilter},
        ports::{RepositoryEntity, RepositoryError, TaskRepository},
    },
    domain::tasks::{Task, TaskPriority, TaskStatus},
    infrastructure::database::open_connection,
};

use super::mapping::map_task_row;

const TASK_COLUMNS: &str = "
    id,
    project_id,
    title,
    description,
    status,
    priority,
    due_date,
    completed_at,
    archived_at,
    created_at,
    updated_at
";

pub struct SqliteTaskRepository {
    database_path: PathBuf,
}

impl SqliteTaskRepository {
    pub fn new(database_path: impl AsRef<Path>) -> Self {
        Self {
            database_path: database_path.as_ref().to_path_buf(),
        }
    }

    fn open(&self) -> Result<rusqlite::Connection, RepositoryError> {
        open_connection(&self.database_path)
            .map_err(|error| RepositoryError::Storage(error.to_string()))
    }

    fn validate_project_assignment(
        connection: &rusqlite::Connection,
        project_id: i64,
    ) -> Result<(), RepositoryError> {
        let mut statement = connection
            .prepare(
                "SELECT status
                 FROM projects
                 WHERE id = ?1",
            )
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        let mut rows = statement
            .query([project_id])
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        let Some(row) = rows
            .next()
            .map_err(|error| RepositoryError::Storage(error.to_string()))?
        else {
            return Err(RepositoryError::RelatedProjectNotFound(project_id));
        };

        let status: String = row
            .get(0)
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        if status == "archived" {
            return Err(RepositoryError::RelatedProjectArchived(project_id));
        }

        Ok(())
    }

    fn find_on_connection(
        connection: &rusqlite::Connection,
        id: i64,
    ) -> Result<Option<Task>, RepositoryError> {
        let sql = format!(
            "SELECT {TASK_COLUMNS}
             FROM tasks
             WHERE id = ?1"
        );

        let mut statement = connection
            .prepare(&sql)
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        let mut rows = statement
            .query([id])
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        let Some(row) = rows
            .next()
            .map_err(|error| RepositoryError::Storage(error.to_string()))?
        else {
            return Ok(None);
        };

        Ok(Some(map_task_row(row)?))
    }
}

impl TaskRepository for SqliteTaskRepository {
    fn create(&self, input: &CreateTaskInput) -> Result<Task, RepositoryError> {
        input
            .validate()
            .map_err(|error| RepositoryError::InvalidStoredData {
                entity: RepositoryEntity::Task,
                reason: format!("Invalid task input: {error}"),
            })?;

        let task = input.to_domain();
        let mut connection = self.open()?;

        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        if let Some(project_id) = task.project_id {
            Self::validate_project_assignment(&transaction, project_id)?;
        }

        transaction
            .execute(
                "INSERT INTO tasks (
                    project_id,
                    title,
                    description,
                    priority,
                    due_date
                )
                VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    task.project_id,
                    task.title.trim(),
                    task.description,
                    match task.priority {
                        TaskPriority::Low => "low",
                        TaskPriority::Medium => "medium",
                        TaskPriority::High => "high",
                    },
                    task.due_date.as_ref().map(|date| date.as_str()),
                ],
            )
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        let id = transaction.last_insert_rowid();

        let created =
            Self::find_on_connection(&transaction, id)?.ok_or(RepositoryError::NotFound {
                entity: RepositoryEntity::Task,
                id,
            })?;

        transaction
            .commit()
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        Ok(created)
    }

    fn find_by_id(&self, id: i64) -> Result<Option<Task>, RepositoryError> {
        let connection = self.open()?;
        Self::find_on_connection(&connection, id)
    }

    fn list(&self, filter: TaskFilter) -> Result<Vec<Task>, RepositoryError> {
        let connection = self.open()?;

        let mut sql = format!(
            "SELECT {TASK_COLUMNS}
             FROM tasks
             WHERE 1 = 1"
        );

        let mut values: Vec<Value> = Vec::new();

        if !filter.include_archived {
            sql.push_str(" AND archived_at IS NULL");
        }

        match filter.project {
            TaskProjectFilter::Any => {}
            TaskProjectFilter::Inbox => {
                sql.push_str(" AND project_id IS NULL");
            }
            TaskProjectFilter::Project(project_id) => {
                sql.push_str(" AND project_id = ?");
                values.push(Value::Integer(project_id));
            }
        }

        if let Some(status) = filter.status {
            sql.push_str(" AND status = ?");

            values.push(Value::Text(
                match status {
                    TaskStatus::Todo => "todo",
                    TaskStatus::InProgress => "in_progress",
                    TaskStatus::Completed => "completed",
                }
                .to_string(),
            ));
        }

        if let Some(priority) = filter.priority {
            sql.push_str(" AND priority = ?");

            values.push(Value::Text(
                match priority {
                    TaskPriority::Low => "low",
                    TaskPriority::Medium => "medium",
                    TaskPriority::High => "high",
                }
                .to_string(),
            ));
        }

        sql.push_str(" ORDER BY updated_at DESC, id DESC");

        let mut statement = connection
            .prepare(&sql)
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        let mut rows = statement
            .query(rusqlite::params_from_iter(values))
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        let mut tasks = Vec::new();

        while let Some(row) = rows
            .next()
            .map_err(|error| RepositoryError::Storage(error.to_string()))?
        {
            tasks.push(map_task_row(row)?);
        }

        Ok(tasks)
    }

    fn save(&self, task: &Task) -> Result<(), RepositoryError> {
        task.validate()
            .map_err(|error| RepositoryError::InvalidStoredData {
                entity: RepositoryEntity::Task,
                reason: format!("Invalid task state: {error}"),
            })?;

        let mut connection = self.open()?;

        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        let existing_project_id: Option<i64> = {
            let mut statement = transaction
                .prepare(
                    "SELECT project_id
                     FROM tasks
                     WHERE id = ?1",
                )
                .map_err(|error| RepositoryError::Storage(error.to_string()))?;

            let mut rows = statement
                .query([task.id])
                .map_err(|error| RepositoryError::Storage(error.to_string()))?;

            let Some(row) = rows
                .next()
                .map_err(|error| RepositoryError::Storage(error.to_string()))?
            else {
                return Err(RepositoryError::NotFound {
                    entity: RepositoryEntity::Task,
                    id: task.id,
                });
            };

            row.get(0)
                .map_err(|error| RepositoryError::Storage(error.to_string()))?
        };

        if task.project_id != existing_project_id {
            if let Some(project_id) = task.project_id {
                Self::validate_project_assignment(&transaction, project_id)?;
            }
        }

        let affected = transaction
            .execute(
                "UPDATE tasks
                 SET project_id = ?1,
                     title = ?2,
                     description = ?3,
                     status = ?4,
                     priority = ?5,
                     due_date = ?6,
                     completed_at = ?7,
                     archived_at = ?8,
                     created_at = ?9,
                     updated_at = ?10
                 WHERE id = ?11",
                params![
                    task.project_id,
                    task.title.trim(),
                    task.description,
                    match task.status {
                        TaskStatus::Todo => "todo",
                        TaskStatus::InProgress => "in_progress",
                        TaskStatus::Completed => "completed",
                    },
                    match task.priority {
                        TaskPriority::Low => "low",
                        TaskPriority::Medium => "medium",
                        TaskPriority::High => "high",
                    },
                    task.due_date.as_ref().map(|date| date.as_str()),
                    task.completed_at,
                    task.archived_at,
                    task.created_at,
                    task.updated_at,
                    task.id,
                ],
            )
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        if affected == 0 {
            return Err(RepositoryError::NotFound {
                entity: RepositoryEntity::Task,
                id: task.id,
            });
        }

        transaction
            .commit()
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::{
        application::tasks::dto::{CreateTaskInput, TaskFilter, TaskProjectFilter},
        domain::tasks::{TaskPriority, TaskStatus},
        infrastructure::database::run_migrations,
    };

    use tempfile::TempDir;

    const NOW: &str = "2027-01-01T10:00:00Z";
    const LATER: &str = "2027-01-01T11:00:00Z";

    struct TestContext {
        _directory: TempDir,
        repository: SqliteTaskRepository,
    }

    fn setup() -> TestContext {
        let directory = tempfile::tempdir().expect("temporary directory");
        let database_path = directory.path().join("task-repository-test.sqlite");

        let mut connection = open_connection(&database_path).expect("open test database");

        run_migrations(&mut connection).expect("run database migrations");

        TestContext {
            _directory: directory,
            repository: SqliteTaskRepository::new(database_path),
        }
    }

    fn create_project(context: &TestContext, name: &str) -> i64 {
        let connection = context.repository.open().expect("open database");

        connection
            .execute("INSERT INTO projects (name) VALUES (?1)", [name])
            .expect("create project");

        connection.last_insert_rowid()
    }

    fn archive_project(context: &TestContext, project_id: i64) {
        let connection = context.repository.open().expect("open database");

        connection
            .execute(
                "UPDATE projects
                 SET status = 'archived',
                     archived_at = ?1,
                     updated_at = ?1
                 WHERE id = ?2",
                params![NOW, project_id],
            )
            .expect("archive project");
    }

    fn create_input(
        project_id: Option<i64>,
        title: &str,
        priority: TaskPriority,
    ) -> CreateTaskInput {
        CreateTaskInput {
            project_id,
            title: title.to_owned(),
            description: None,
            priority,
            due_date: None,
        }
    }

    fn create_task(
        context: &TestContext,
        project_id: Option<i64>,
        title: &str,
        priority: TaskPriority,
    ) -> Task {
        context
            .repository
            .create(&create_input(project_id, title, priority))
            .expect("create task")
    }

    fn update_task_status(task: &mut Task, status: TaskStatus) {
        task.set_status(status, LATER).expect("change task status");
    }

    // CREATE

    #[test]
    fn create_persists_valid_inbox_task() {
        let context = setup();

        let task = create_task(&context, None, "Inbox task", TaskPriority::High);

        assert!(task.id > 0);
        assert_eq!(task.project_id, None);
        assert_eq!(task.title, "Inbox task");
        assert_eq!(task.status, TaskStatus::Todo);
        assert_eq!(task.priority, TaskPriority::High);
        assert_eq!(task.archived_at, None);
        assert_eq!(task.completed_at, None);
    }

    #[test]
    fn create_persists_task_with_existing_active_project() {
        let context = setup();
        let project_id = create_project(&context, "Active project");

        let task = create_task(
            &context,
            Some(project_id),
            "Project task",
            TaskPriority::Medium,
        );

        assert_eq!(task.project_id, Some(project_id));
    }

    #[test]
    fn create_rejects_missing_project() {
        let context = setup();

        let result = context.repository.create(&create_input(
            Some(999),
            "Invalid assignment",
            TaskPriority::Medium,
        ));

        assert_eq!(result, Err(RepositoryError::RelatedProjectNotFound(999)));
    }

    #[test]
    fn create_rejects_archived_project() {
        let context = setup();
        let project_id = create_project(&context, "Archived project");

        archive_project(&context, project_id);

        let result = context.repository.create(&create_input(
            Some(project_id),
            "Invalid assignment",
            TaskPriority::Medium,
        ));

        assert_eq!(
            result,
            Err(RepositoryError::RelatedProjectArchived(project_id))
        );
    }

    #[test]
    fn create_rejects_invalid_task_title() {
        let context = setup();

        let result = context
            .repository
            .create(&create_input(None, "   ", TaskPriority::Medium));

        assert!(matches!(
            result,
            Err(RepositoryError::InvalidStoredData {
                entity: RepositoryEntity::Task,
                ..
            })
        ));
    }

    // FIND

    #[test]
    fn find_by_id_returns_existing_task() {
        let context = setup();
        let created = create_task(&context, None, "Find me", TaskPriority::Medium);

        let found = context
            .repository
            .find_by_id(created.id)
            .expect("find task")
            .expect("task exists");

        assert_eq!(found, created);
    }

    #[test]
    fn find_by_id_returns_none_for_missing_task() {
        let context = setup();

        let result = context
            .repository
            .find_by_id(999)
            .expect("find missing task");

        assert_eq!(result, None);
    }

    // LIST AND FILTERS

    #[test]
    fn list_returns_all_non_archived_tasks_by_default() {
        let context = setup();

        create_task(&context, None, "Inbox task", TaskPriority::Low);

        let project_id = create_project(&context, "Project");
        create_task(
            &context,
            Some(project_id),
            "Project task",
            TaskPriority::High,
        );

        let tasks = context
            .repository
            .list(TaskFilter::default())
            .expect("list tasks");

        assert_eq!(tasks.len(), 2);
    }

    #[test]
    fn list_distinguishes_inbox_from_any_project_scope() {
        let context = setup();

        create_task(&context, None, "Inbox task", TaskPriority::Low);

        let project_id = create_project(&context, "Project");
        create_task(
            &context,
            Some(project_id),
            "Project task",
            TaskPriority::High,
        );

        let inbox = context
            .repository
            .list(TaskFilter {
                project: TaskProjectFilter::Inbox,
                ..Default::default()
            })
            .expect("list inbox");

        assert_eq!(inbox.len(), 1);
        assert_eq!(inbox[0].project_id, None);

        let all = context
            .repository
            .list(TaskFilter {
                project: TaskProjectFilter::Any,
                ..Default::default()
            })
            .expect("list all");

        assert_eq!(all.len(), 2);
    }

    #[test]
    fn list_filters_by_project_status_and_priority() {
        let context = setup();
        let project_id = create_project(&context, "Project");

        let mut completed = create_task(
            &context,
            Some(project_id),
            "Completed high priority",
            TaskPriority::High,
        );

        update_task_status(&mut completed, TaskStatus::Completed);
        context.repository.save(&completed).expect("save completed");

        create_task(
            &context,
            Some(project_id),
            "Todo low priority",
            TaskPriority::Low,
        );

        let tasks = context
            .repository
            .list(TaskFilter {
                project: TaskProjectFilter::Project(project_id),
                status: Some(TaskStatus::Completed),
                priority: Some(TaskPriority::High),
                include_archived: false,
            })
            .expect("list filtered tasks");

        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "Completed high priority");
    }

    #[test]
    fn list_excludes_archived_tasks_unless_requested() {
        let context = setup();

        let mut task = create_task(&context, None, "Archived task", TaskPriority::Medium);

        task.archive(NOW).expect("archive task");
        context.repository.save(&task).expect("save archived task");

        let default_tasks = context
            .repository
            .list(TaskFilter::default())
            .expect("list default tasks");

        assert!(default_tasks.is_empty());

        let archived_tasks = context
            .repository
            .list(TaskFilter {
                include_archived: true,
                ..Default::default()
            })
            .expect("list including archived tasks");

        assert_eq!(archived_tasks.len(), 1);
        assert!(archived_tasks[0].archived_at.is_some());
    }

    // SAVE AND RELATIONSHIP INTEGRITY

    #[test]
    fn save_updates_existing_task() {
        let context = setup();
        let mut task = create_task(&context, None, "Original title", TaskPriority::Low);

        task.title = "Updated title".to_owned();
        task.description = Some("Updated description".to_owned());
        task.priority = TaskPriority::High;
        task.updated_at = LATER.to_owned();

        context.repository.save(&task).expect("save task");

        let saved = context
            .repository
            .find_by_id(task.id)
            .expect("find task")
            .expect("task exists");

        assert_eq!(saved.title, "Updated title");
        assert_eq!(saved.description.as_deref(), Some("Updated description"));
        assert_eq!(saved.priority, TaskPriority::High);
        assert_eq!(saved.updated_at, LATER);
    }

    #[test]
    fn save_returns_not_found_for_missing_task() {
        let context = setup();

        let task = Task {
            id: 999,
            project_id: None,
            title: "Missing task".to_owned(),
            description: None,
            status: TaskStatus::Todo,
            priority: TaskPriority::Medium,
            due_date: None,
            completed_at: None,
            archived_at: None,
            created_at: NOW.to_owned(),
            updated_at: NOW.to_owned(),
        };

        let result = context.repository.save(&task);

        assert_eq!(
            result,
            Err(RepositoryError::NotFound {
                entity: RepositoryEntity::Task,
                id: 999,
            })
        );
    }

    #[test]
    fn save_rejects_assignment_to_archived_project() {
        let context = setup();

        let project_id = create_project(&context, "Archived project");
        let mut task = create_task(&context, None, "Inbox task", TaskPriority::Medium);

        archive_project(&context, project_id);

        task.project_id = Some(project_id);
        task.updated_at = LATER.to_owned();

        let result = context.repository.save(&task);

        assert_eq!(
            result,
            Err(RepositoryError::RelatedProjectArchived(project_id))
        );

        let persisted = context
            .repository
            .find_by_id(task.id)
            .expect("find task")
            .expect("task still exists");

        assert_eq!(persisted.project_id, None);
    }

    #[test]
    fn existing_task_remains_editable_after_project_is_archived() {
        let context = setup();
        let project_id = create_project(&context, "Project");

        let mut task = create_task(
            &context,
            Some(project_id),
            "Existing project task",
            TaskPriority::Medium,
        );

        archive_project(&context, project_id);

        task.title = "Edited after project archive".to_owned();
        task.updated_at = LATER.to_owned();

        context
            .repository
            .save(&task)
            .expect("existing assignment remains editable");

        let saved = context
            .repository
            .find_by_id(task.id)
            .expect("find task")
            .expect("task exists");

        assert_eq!(saved.project_id, Some(project_id));
        assert_eq!(saved.title, "Edited after project archive");
    }

    #[test]
    fn save_allows_moving_existing_task_to_inbox() {
        let context = setup();
        let project_id = create_project(&context, "Project");

        let mut task = create_task(
            &context,
            Some(project_id),
            "Move to inbox",
            TaskPriority::Medium,
        );

        task.project_id = None;
        task.updated_at = LATER.to_owned();

        context.repository.save(&task).expect("move task to inbox");

        let saved = context
            .repository
            .find_by_id(task.id)
            .expect("find task")
            .expect("task exists");

        assert_eq!(saved.project_id, None);
    }

    #[test]
    fn deleting_project_with_tasks_is_restricted_by_foreign_key() {
        let context = setup();
        let project_id = create_project(&context, "Project");

        create_task(
            &context,
            Some(project_id),
            "Retained task",
            TaskPriority::Medium,
        );

        let connection = context.repository.open().expect("open database");

        let result = connection.execute("DELETE FROM projects WHERE id = ?1", [project_id]);

        assert!(result.is_err());

        let task_count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM tasks WHERE project_id = ?1",
                [project_id],
                |row| row.get(0),
            )
            .expect("count retained tasks");

        assert_eq!(task_count, 1);
    }
}
