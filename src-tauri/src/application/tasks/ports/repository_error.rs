use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepositoryEntity {
    Project,
    Task,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RepositoryError {
    #[error("The {entity:?} record with id {id} was not found.")]
    NotFound { entity: RepositoryEntity, id: i64 },
    #[error("The related project with id {0} was not found.")]
    RelatedProjectNotFound(i64),
    #[error("The related project with id {0} is archived.")]
    RelatedProjectArchived(i64),
    #[error("Stored {entity:?} data is invalid: {reason}")]
    InvalidStoredData {
        entity: RepositoryEntity,
        reason: String,
    },
    #[error("The local database operation failed: {0}")]
    Storage(String),
}
