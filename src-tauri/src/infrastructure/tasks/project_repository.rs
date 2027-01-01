use std::path::{Path, PathBuf};

use rusqlite::params;

use crate::{
    application::tasks::{
        dto::{CreateProjectInput, ProjectFilter},
        ports::{ProjectRepository, RepositoryEntity, RepositoryError},
    },
    domain::tasks::{Project, ProjectStatus},
    infrastructure::database::open_connection,
};

use super::mapping::map_project_row;

const PROJECT_COLUMNS: &str = "
    id,
    name,
    description,
    status,
    start_date,
    due_date,
    archived_at,
    created_at,
    updated_at
";

pub struct SqliteProjectRepository {
    database_path: PathBuf,
}

impl SqliteProjectRepository {
    pub fn new(database_path: impl AsRef<Path>) -> Self {
        Self {
            database_path: database_path.as_ref().to_path_buf(),
        }
    }

    fn open(&self) -> Result<rusqlite::Connection, RepositoryError> {
        let connection = open_connection(&self.database_path)
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        Ok(connection)
    }
}

impl ProjectRepository for SqliteProjectRepository {
    fn create(&self, input: &CreateProjectInput) -> Result<Project, RepositoryError> {
        input
            .validate()
            .map_err(|error| RepositoryError::InvalidStoredData {
                entity: RepositoryEntity::Project,
                reason: format!("Invalid project input: {error}"),
            })?;

        let connection = self.open()?;

        connection
            .execute(
                "INSERT INTO projects (name, description, start_date, due_date)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    input.name.trim(),
                    input.description,
                    input.start_date.as_ref().map(|date| date.as_str()),
                    input.due_date.as_ref().map(|date| date.as_str()),
                ],
            )
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        let id = connection.last_insert_rowid();

        self.find_by_id(id)?.ok_or(RepositoryError::NotFound {
            entity: RepositoryEntity::Project,
            id,
        })
    }

    fn find_by_id(&self, id: i64) -> Result<Option<Project>, RepositoryError> {
        let connection = self.open()?;

        let sql = format!(
            "SELECT {PROJECT_COLUMNS}
            FROM projects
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

        let project = map_project_row(row)?;

        Ok(Some(project))
    }

    fn list(&self, filter: ProjectFilter) -> Result<Vec<Project>, RepositoryError> {
        let connection = self.open()?;

        let mut sql = format!(
            "SELECT {PROJECT_COLUMNS}
            FROM projects
            WHERE 1 = 1"
        );

        let status = filter.status.map(|status| match status {
            ProjectStatus::Active => "active",
            ProjectStatus::Completed => "completed",
            ProjectStatus::Archived => "archived",
        });

        if !filter.include_archived {
            sql.push_str(" AND archived_at IS NULL");
        }

        if status.is_some() {
            sql.push_str(" AND status = ?1");
        }

        sql.push_str(" ORDER BY updated_at DESC, id DESC");

        let mut statement = connection
            .prepare(&sql)
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        let mut rows = if let Some(status) = status {
            statement
                .query([status])
                .map_err(|error| RepositoryError::Storage(error.to_string()))?
        } else {
            statement
                .query([])
                .map_err(|error| RepositoryError::Storage(error.to_string()))?
        };

        let mut projects = Vec::new();

        while let Some(row) = rows
            .next()
            .map_err(|error| RepositoryError::Storage(error.to_string()))?
        {
            projects.push(map_project_row(row)?);
        }

        Ok(projects)
    }

    fn save(&self, project: &Project) -> Result<(), RepositoryError> {
        project
            .validate()
            .map_err(|error| RepositoryError::InvalidStoredData {
                entity: RepositoryEntity::Project,
                reason: format!("Invalid project state: {error}"),
            })?;

        let connection = self.open()?;

        let affected = connection
            .execute(
                "UPDATE projects
                 SET name = ?1,
                     description = ?2,
                     status = ?3,
                     start_date = ?4,
                     due_date = ?5,
                     archived_at = ?6,
                     created_at = ?7,
                     updated_at = ?8
                 WHERE id = ?9",
                params![
                    project.name.trim(),
                    project.description,
                    match project.status {
                        ProjectStatus::Active => "active",
                        ProjectStatus::Completed => "completed",
                        ProjectStatus::Archived => "archived",
                    },
                    project.start_date.as_ref().map(|date| date.as_str()),
                    project.due_date.as_ref().map(|date| date.as_str()),
                    project.archived_at,
                    project.created_at,
                    project.updated_at,
                    project.id,
                ],
            )
            .map_err(|error| RepositoryError::Storage(error.to_string()))?;

        if affected == 0 {
            return Err(RepositoryError::NotFound {
                entity: RepositoryEntity::Project,
                id: project.id,
            });
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::application::tasks::dto::CreateProjectInput;
    use crate::domain::tasks::ProjectStatus;
    use crate::infrastructure::database::run_migrations;

    use tempfile::TempDir;

    fn setup_repository() -> (TempDir, SqliteProjectRepository) {
        let directory = tempfile::tempdir().expect("failed to create temp directory");
        let database_path = directory.path().join("projects.sqlite");

        let mut connection = open_connection(&database_path).expect("failed to open test database");

        run_migrations(&mut connection).expect("failed to run migrations");

        drop(connection);

        let repository = SqliteProjectRepository::new(&database_path);

        (directory, repository)
    }

    fn create_input(name: &str) -> CreateProjectInput {
        CreateProjectInput {
            name: name.to_string(),
            description: Some("Test project".to_string()),
            start_date: None,
            due_date: None,
        }
    }

    #[test]
    fn create_project_persists_valid_project() {
        let (_directory, repository) = setup_repository();

        let project = repository
            .create(&create_input("PersonalOS"))
            .expect("project creation should succeed");

        assert!(project.id > 0);
        assert_eq!(project.name, "PersonalOS");
        assert_eq!(project.status, ProjectStatus::Active);
        assert!(project.created_at.len() > 0);
    }

    #[test]
    fn find_by_id_returns_existing_project() {
        let (_directory, repository) = setup_repository();

        let created = repository
            .create(&create_input("Project A"))
            .expect("project creation should succeed");

        let found = repository
            .find_by_id(created.id)
            .expect("query should succeed")
            .expect("project should exist");

        assert_eq!(found.id, created.id);
        assert_eq!(found.name, "Project A");
    }

    #[test]
    fn find_by_id_returns_none_for_missing_project() {
        let (_directory, repository) = setup_repository();

        let found = repository.find_by_id(9999).expect("query should succeed");

        assert!(found.is_none());
    }

    #[test]
    fn list_returns_projects_matching_status_filter() {
        let (_directory, repository) = setup_repository();

        repository
            .create(&create_input("Active Project"))
            .expect("project creation should succeed");

        let completed = repository
            .create(&create_input("Completed Project"))
            .expect("project creation should succeed");

        let mut completed_project = completed;
        completed_project
            .mark_completed("2027-01-01T12:00:00Z")
            .expect("project completion should succeed");

        repository
            .save(&completed_project)
            .expect("project save should succeed");

        let projects = repository
            .list(ProjectFilter {
                status: Some(ProjectStatus::Active),
                include_archived: false,
            })
            .expect("project listing should succeed");

        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].name, "Active Project");
    }

    #[test]
    fn list_excludes_archived_projects_by_default() {
        let (_directory, repository) = setup_repository();

        let mut project = repository
            .create(&create_input("Archived Project"))
            .expect("project creation should succeed");

        project
            .archive("2027-01-01T12:00:00Z")
            .expect("project archive should succeed");

        repository
            .save(&project)
            .expect("project save should succeed");

        let projects = repository
            .list(ProjectFilter::default())
            .expect("project listing should succeed");

        assert!(projects.is_empty());
    }

    #[test]
    fn list_includes_archived_projects_when_requested() {
        let (_directory, repository) = setup_repository();

        let mut project = repository
            .create(&create_input("Archived Project"))
            .expect("project creation should succeed");

        project
            .archive("2027-01-01T12:00:00Z")
            .expect("project archive should succeed");

        repository
            .save(&project)
            .expect("project save should succeed");

        let projects = repository
            .list(ProjectFilter {
                status: None,
                include_archived: true,
            })
            .expect("project listing should succeed");

        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].status, ProjectStatus::Archived);
    }

    #[test]
    fn archived_status_filter_respects_include_archived_flag() {
        let (_directory, repository) = setup_repository();

        let mut project = repository
            .create(&create_input("Archived Project"))
            .expect("project creation should succeed");

        project
            .archive("2027-01-01T12:00:00Z")
            .expect("project archive should succeed");

        repository
            .save(&project)
            .expect("project save should succeed");

        let excluded = repository
            .list(ProjectFilter {
                status: Some(ProjectStatus::Archived),
                include_archived: false,
            })
            .expect("project listing should succeed");

        let included = repository
            .list(ProjectFilter {
                status: Some(ProjectStatus::Archived),
                include_archived: true,
            })
            .expect("project listing should succeed");

        assert!(excluded.is_empty());
        assert_eq!(included.len(), 1);
    }

    #[test]
    fn save_updates_existing_project() {
        let (_directory, repository) = setup_repository();

        let mut project = repository
            .create(&create_input("Original Name"))
            .expect("project creation should succeed");

        project.name = "Updated Name".to_string();
        project.description = Some("Updated description".to_string());

        repository
            .save(&project)
            .expect("project save should succeed");

        let saved = repository
            .find_by_id(project.id)
            .expect("query should succeed")
            .expect("project should exist");

        assert_eq!(saved.name, "Updated Name");
        assert_eq!(saved.description.as_deref(), Some("Updated description"));
    }

    #[test]
    fn save_returns_not_found_for_missing_project() {
        let (_directory, repository) = setup_repository();

        let mut project = repository
            .create(&create_input("Existing Project"))
            .expect("project creation should succeed");

        project.id = 9999;

        let result = repository.save(&project);

        assert!(matches!(
            result,
            Err(RepositoryError::NotFound {
                entity: RepositoryEntity::Project,
                id: 9999,
            })
        ));
    }

    #[test]
    fn create_rejects_invalid_project_name() {
        let (_directory, repository) = setup_repository();

        let result = repository.create(&create_input("   "));

        assert!(matches!(
            result,
            Err(RepositoryError::InvalidStoredData {
                entity: RepositoryEntity::Project,
                ..
            })
        ));
    }
}
