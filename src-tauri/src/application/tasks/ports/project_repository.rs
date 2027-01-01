use crate::domain::tasks::Project;

use super::repository_error::RepositoryError;
use crate::application::tasks::dto::{CreateProjectInput, ProjectFilter};

/// Persistence boundary for project records.
///
/// Implementations own SQL, row mapping, and connection/transaction handling. They must not
/// decide project lifecycle transitions; callers pass a domain-validated `Project` to `save`.
pub trait ProjectRepository {
    fn create(&self, input: &CreateProjectInput) -> Result<Project, RepositoryError>;

    fn find_by_id(&self, id: i64) -> Result<Option<Project>, RepositoryError>;

    fn list(&self, filter: ProjectFilter) -> Result<Vec<Project>, RepositoryError>;

    /// Persists an already-validated project state. Returns `NotFound` if the row no longer exists.
    fn save(&self, project: &Project) -> Result<(), RepositoryError>;
}
