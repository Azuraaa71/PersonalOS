use crate::domain::tasks::Task;

use super::repository_error::RepositoryError;
use crate::application::tasks::dto::{CreateTaskInput, TaskFilter};

/// Persistence boundary for task records.
///
/// For newly assigned tasks, implementations must check that the referenced project exists
/// and is not archived in the same SQLite write transaction as the insert. On save, perform
/// that check only when `project_id` changes; an existing task must remain editable after its
/// project is archived, and moving it to Inbox (`project_id = None`) is allowed. These checks
/// close validation/persistence races while application/domain code remains responsible for
/// business decisions and user-facing error mapping.
pub trait TaskRepository {
    fn create(&self, input: &CreateTaskInput) -> Result<Task, RepositoryError>;

    fn find_by_id(&self, id: i64) -> Result<Option<Task>, RepositoryError>;

    fn list(&self, filter: TaskFilter) -> Result<Vec<Task>, RepositoryError>;

    /// Persists an already-validated task state. Returns `NotFound` if the row no longer exists.
    /// If `project_id` changes to `Some(id)`, validate that target project in the write transaction.
    fn save(&self, task: &Task) -> Result<(), RepositoryError>;
}
