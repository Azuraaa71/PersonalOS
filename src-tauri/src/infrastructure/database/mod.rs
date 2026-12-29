mod connection;
mod migrations;
pub mod repository;

pub use connection::open_connection;
pub use migrations::run_migrations;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Database operation failed: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("Filesystem operation failed: {0}")]
    Filesystem(#[from] std::io::Error),
    #[error("Database schema version {0} is newer than this application supports.")]
    UnsupportedSchema(i64),
    #[error("No migration is registered for schema version {0}.")]
    MissingMigration(i64),
}

impl AppError {
    pub fn to_user_message(&self) -> String {
        match self {
            Self::Database(_) => {
                "PersonalOS could not complete a local database operation. Your existing data has not been intentionally reset.".to_string()
            }
            Self::Filesystem(_) => {
                "PersonalOS could not access its application data directory. Check the folder permissions and try again.".to_string()
            }
            Self::MissingMigration(version) => {
                format!("PersonalOS is missing the database migration for schema version {version}.")
            }
            Self::UnsupportedSchema(version) => {
                format!("This database uses schema version {version}, which this application does not support. Do not delete the database; update PersonalOS or restore a compatible backup.")
            }
        }
    }
}
