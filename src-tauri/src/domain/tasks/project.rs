use serde::{Deserialize, Serialize};

use super::{validate_project_dates, validate_project_name, DateOnly, TaskValidationError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Active,
    Completed,
    Archived,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub status: ProjectStatus,
    pub start_date: Option<DateOnly>,
    pub due_date: Option<DateOnly>,
    pub archived_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl Project {
    pub fn validate(&self) -> Result<(), TaskValidationError> {
        validate_project_name(&self.name)?;
        validate_project_dates(self.start_date.as_ref(), self.due_date.as_ref())?;
        if self.id <= 0 {
            return Err(TaskValidationError::InvalidId);
        }
        if (self.status == ProjectStatus::Archived) != self.archived_at.is_some() {
            return Err(TaskValidationError::InvalidArchiveState);
        }
        if let Some(timestamp) = self.archived_at.as_deref() {
            super::validate_utc_timestamp(timestamp)?;
        }
        super::validate_utc_timestamp(&self.created_at)?;
        super::validate_utc_timestamp(&self.updated_at)?;
        Ok(())
    }

    pub fn archive(&mut self, archived_at: &str) -> Result<(), TaskValidationError> {
        if self.status == ProjectStatus::Archived {
            return Err(TaskValidationError::ProjectAlreadyArchived);
        }

        super::validate_utc_timestamp(archived_at)?;

        self.status = ProjectStatus::Archived;
        self.archived_at = Some(archived_at.to_owned());
        self.updated_at = archived_at.to_owned();

        Ok(())
    }

    pub fn restore(&mut self, updated_at: &str) -> Result<(), TaskValidationError> {
        super::validate_utc_timestamp(updated_at)?;
        if self.status != ProjectStatus::Archived {
            return Err(TaskValidationError::ProjectNotArchived);
        }
        self.status = ProjectStatus::Active;
        self.archived_at = None;
        self.updated_at = updated_at.to_owned();
        Ok(())
    }

    pub fn mark_completed(&mut self, updated_at: &str) -> Result<(), TaskValidationError> {
        super::validate_utc_timestamp(updated_at)?;
        if self.status == ProjectStatus::Archived {
            return Err(TaskValidationError::ArchivedProject);
        }
        self.status = ProjectStatus::Completed;
        self.updated_at = updated_at.to_owned();
        Ok(())
    }

    pub fn mark_active(&mut self, updated_at: &str) -> Result<(), TaskValidationError> {
        super::validate_utc_timestamp(updated_at)?;
        if self.status == ProjectStatus::Archived {
            return Err(TaskValidationError::ArchivedProject);
        }
        self.status = ProjectStatus::Active;
        self.updated_at = updated_at.to_owned();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_project() -> Project {
        Project {
            id: 1,
            name: "PersonalOS".to_owned(),
            description: None,
            status: ProjectStatus::Active,
            start_date: None,
            due_date: None,
            archived_at: None,
            created_at: "2026-12-29T09:00:00Z".to_owned(),
            updated_at: "2026-12-29T09:00:00Z".to_owned(),
        }
    }

    #[test]
    fn project_can_be_archived_once() {
        let mut project = sample_project();
        let archived_at = "2026-12-29T10:00:00Z";

        project.archive(archived_at).expect("archive project");

        assert_eq!(project.status, ProjectStatus::Archived);
        assert_eq!(project.archived_at.as_deref(), Some(archived_at));
        assert_eq!(project.updated_at, archived_at);
    }

    #[test]
    fn already_archived_project_rejects_repeated_archive_without_mutation() {
        let mut project = sample_project();
        let first_archive = "2026-12-29T10:00:00Z";

        project.archive(first_archive).expect("first archive");

        let original_archived_at = project.archived_at.clone();
        let original_updated_at = project.updated_at.clone();

        assert_eq!(
            project.archive("2026-12-29T11:00:00Z"),
            Err(TaskValidationError::ProjectAlreadyArchived)
        );

        assert_eq!(project.archived_at, original_archived_at);
        assert_eq!(project.updated_at, original_updated_at);
        assert_eq!(project.status, ProjectStatus::Archived);
    }
}
