use serde::{Deserialize, Deserializer, Serialize};

use super::{validate_task_title, validate_utc_timestamp, TaskValidationError};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct DateOnly(String);

impl<'de> Deserialize<'de> for DateOnly {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::parse(value).map_err(serde::de::Error::custom)
    }
}

impl DateOnly {
    pub fn parse(value: impl Into<String>) -> Result<Self, TaskValidationError> {
        let value = value.into();
        let bytes = value.as_bytes();
        if bytes.len() != 10
            || bytes[4] != b'-'
            || bytes[7] != b'-'
            || !bytes
                .iter()
                .enumerate()
                .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
        {
            return Err(TaskValidationError::InvalidDate);
        }

        let year = value[0..4]
            .parse::<u32>()
            .map_err(|_| TaskValidationError::InvalidDate)?;
        let month = value[5..7]
            .parse::<u32>()
            .map_err(|_| TaskValidationError::InvalidDate)?;
        let day = value[8..10]
            .parse::<u32>()
            .map_err(|_| TaskValidationError::InvalidDate)?;
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let days_in_month = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return Err(TaskValidationError::InvalidDate),
        };
        if year == 0 || day == 0 || day > days_in_month {
            return Err(TaskValidationError::InvalidDate);
        }

        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Todo,
    InProgress,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriority {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewTask {
    pub project_id: Option<i64>,
    pub title: String,
    pub description: Option<String>,
    pub priority: TaskPriority,
    pub due_date: Option<DateOnly>,
}

impl NewTask {
    pub fn validate(&self) -> Result<(), TaskValidationError> {
        validate_task_title(&self.title)?;
        if self.project_id.is_some_and(|id| id <= 0) {
            return Err(TaskValidationError::InvalidId);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: i64,
    pub project_id: Option<i64>,
    pub title: String,
    pub description: Option<String>,
    pub status: TaskStatus,
    pub priority: TaskPriority,
    pub due_date: Option<DateOnly>,
    pub completed_at: Option<String>,
    pub archived_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl Task {
    pub fn validate(&self) -> Result<(), TaskValidationError> {
        validate_task_title(&self.title)?;
        if self.id <= 0 || self.project_id.is_some_and(|id| id <= 0) {
            return Err(TaskValidationError::InvalidId);
        }
        if (self.status == TaskStatus::Completed) != self.completed_at.is_some() {
            return Err(TaskValidationError::InvalidCompletionState);
        }
        if let Some(timestamp) = self.completed_at.as_deref() {
            validate_utc_timestamp(timestamp)?;
        }
        if let Some(timestamp) = self.archived_at.as_deref() {
            validate_utc_timestamp(timestamp)?;
        }
        validate_utc_timestamp(&self.created_at)?;
        validate_utc_timestamp(&self.updated_at)?;
        Ok(())
    }

    pub fn set_status(
        &mut self,
        status: TaskStatus,
        changed_at: &str,
    ) -> Result<(), TaskValidationError> {
        validate_utc_timestamp(changed_at)?;
        if self.archived_at.is_some() {
            return Err(TaskValidationError::TaskArchived);
        }
        self.status = status;
        self.completed_at = if status == TaskStatus::Completed {
            Some(changed_at.to_owned())
        } else {
            None
        };
        self.updated_at = changed_at.to_owned();
        Ok(())
    }

    pub fn archive(&mut self, archived_at: &str) -> Result<(), TaskValidationError> {
        if self.archived_at.is_some() {
            return Err(TaskValidationError::TaskAlreadyArchived);
        }

        validate_utc_timestamp(archived_at)?;

        self.archived_at = Some(archived_at.to_owned());
        self.updated_at = archived_at.to_owned();

        Ok(())
    }

    pub fn unarchive(&mut self, updated_at: &str) -> Result<(), TaskValidationError> {
        validate_utc_timestamp(updated_at)?;
        if self.archived_at.is_none() {
            return Err(TaskValidationError::TaskNotArchived);
        }
        self.archived_at = None;
        self.updated_at = updated_at.to_owned();
        Ok(())
    }

    pub fn is_overdue(&self, today_local: &DateOnly) -> bool {
        self.archived_at.is_none()
            && self.status != TaskStatus::Completed
            && self
                .due_date
                .as_ref()
                .is_some_and(|due_date| due_date < today_local)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_only_accepts_valid_calendar_dates_and_rejects_invalid_dates() {
        assert!(DateOnly::parse("2024-02-29").is_ok());
        assert!(DateOnly::parse("2025-02-29").is_err());
        assert!(DateOnly::parse("2026-13-01").is_err());
        assert!(DateOnly::parse("2026-04-31").is_err());
        assert!(DateOnly::parse("2026-2-01").is_err());
    }

    #[test]
    fn changing_task_status_sets_and_clears_completion_timestamp() {
        let mut task = Task {
            id: 1,
            project_id: None,
            title: "Write tests".to_owned(),
            description: None,
            status: TaskStatus::Todo,
            priority: TaskPriority::Medium,
            due_date: None,
            completed_at: None,
            archived_at: None,
            created_at: "2026-12-29T09:00:00Z".to_owned(),
            updated_at: "2026-12-29T09:00:00Z".to_owned(),
        };

        task.set_status(TaskStatus::Completed, "2026-12-29T10:00:00Z")
            .expect("complete task");
        assert_eq!(task.completed_at.as_deref(), Some("2026-12-29T10:00:00Z"));

        task.set_status(TaskStatus::InProgress, "2026-12-29T11:00:00Z")
            .expect("reopen task");
        assert_eq!(task.completed_at, None);
    }

    #[test]
    fn archived_task_must_be_restored_before_status_change() {
        let mut task = Task {
            id: 1,
            project_id: None,
            title: "Archived task".to_owned(),
            description: None,
            status: TaskStatus::Todo,
            priority: TaskPriority::Medium,
            due_date: None,
            completed_at: None,
            archived_at: Some("2026-12-29T10:00:00Z".to_owned()),
            created_at: "2026-12-29T09:00:00Z".to_owned(),
            updated_at: "2026-12-29T10:00:00Z".to_owned(),
        };

        assert_eq!(
            task.set_status(TaskStatus::Completed, "2026-12-29T11:00:00Z"),
            Err(TaskValidationError::TaskArchived)
        );
    }

    #[test]
    fn task_can_be_archived_once() {
        let mut task = Task {
            id: 1,
            project_id: None,
            title: "Write tests".to_owned(),
            description: None,
            status: TaskStatus::Todo,
            priority: TaskPriority::Medium,
            due_date: None,
            completed_at: None,
            archived_at: None,
            created_at: "2026-12-29T09:00:00Z".to_owned(),
            updated_at: "2026-12-29T09:00:00Z".to_owned(),
        };

        let archived_at = "2026-12-29T10:00:00Z";

        task.archive(archived_at).expect("archive task");

        assert_eq!(task.archived_at.as_deref(), Some(archived_at));
        assert_eq!(task.updated_at, archived_at);
    }

    #[test]
    fn already_archived_task_rejects_repeated_archive_without_mutation() {
        let mut task = Task {
            id: 1,
            project_id: None,
            title: "Write tests".to_owned(),
            description: None,
            status: TaskStatus::Todo,
            priority: TaskPriority::Medium,
            due_date: None,
            completed_at: None,
            archived_at: None,
            created_at: "2026-12-29T09:00:00Z".to_owned(),
            updated_at: "2026-12-29T09:00:00Z".to_owned(),
        };

        let first_archive = "2026-12-29T10:00:00Z";

        task.archive(first_archive).expect("first archive");

        let original_archived_at = task.archived_at.clone();
        let original_updated_at = task.updated_at.clone();

        assert_eq!(
            task.archive("2026-12-29T11:00:00Z"),
            Err(TaskValidationError::TaskAlreadyArchived)
        );

        assert_eq!(task.archived_at, original_archived_at);
        assert_eq!(task.updated_at, original_updated_at);
        assert!(task.archived_at.is_some());
    }
}
