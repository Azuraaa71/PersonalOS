use std::path::PathBuf;

#[derive(Clone)]
pub struct AppState {
    pub database_path: PathBuf,
}

impl AppState {
    pub fn new(database_path: PathBuf) -> Self {
        Self { database_path }
    }
}
