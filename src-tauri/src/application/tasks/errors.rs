use thiserror::Error;

use crate::domain::tasks::TaskValidationError;

use super::ports::{RepositoryEntity, RepositoryError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskResource {
    Project,
    Task,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TasksApplicationError {
    #[error(transparent)]
    Validation(#[from] TaskValidationError),
    #[error("The {resource:?} record with id {id} was not found.")]
    NotFound { resource: TaskResource, id: i64 },
    #[error(transparent)]
    Repository(RepositoryError),
}

impl From<RepositoryError> for TasksApplicationError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound { entity, id } => Self::NotFound {
                resource: map_repository_entity(entity),
                id,
            },
            RepositoryError::RelatedProjectNotFound(id) => Self::NotFound {
                resource: TaskResource::Project,
                id,
            },
            RepositoryError::RelatedProjectArchived(_) => {
                Self::Validation(TaskValidationError::ArchivedProject)
            }
            other => Self::Repository(other),
        }
    }
}

fn map_repository_entity(entity: RepositoryEntity) -> TaskResource {
    match entity {
        RepositoryEntity::Project => TaskResource::Project,
        RepositoryEntity::Task => TaskResource::Task,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repository_not_found_errors_become_application_not_found_errors() {
        let project_error = TasksApplicationError::from(RepositoryError::NotFound {
            entity: RepositoryEntity::Project,
            id: 12,
        });
        assert_eq!(
            project_error,
            TasksApplicationError::NotFound {
                resource: TaskResource::Project,
                id: 12,
            }
        );

        let task_error = TasksApplicationError::from(RepositoryError::NotFound {
            entity: RepositoryEntity::Task,
            id: 34,
        });
        assert_eq!(
            task_error,
            TasksApplicationError::NotFound {
                resource: TaskResource::Task,
                id: 34,
            }
        );
    }

    #[test]
    fn archived_project_errors_become_domain_validation_errors() {
        let error = TasksApplicationError::from(RepositoryError::RelatedProjectArchived(12));

        assert_eq!(
            error,
            TasksApplicationError::Validation(TaskValidationError::ArchivedProject)
        );
    }

    #[test]
    fn storage_errors_remain_distinct_at_application_boundary() {
        let error = TasksApplicationError::from(RepositoryError::Storage("locked".to_owned()));
        assert_eq!(
            error,
            TasksApplicationError::Repository(RepositoryError::Storage("locked".to_owned()))
        );
    }
}
