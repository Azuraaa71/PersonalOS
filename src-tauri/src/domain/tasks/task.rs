use serde::{Deserialize, Serialize};

use super::{validate_task_description, validate_task_title, validate_utc_timestamp, TaskValidationError};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DateOnly(String);

impl DateOnly {
    pub fn parse(value: impl Into<String>) -> Result<Self, TaskValidationError> {
        let value = value.into();
        let bytes = value.as_bytes();
        if bytes.len() != 10
            || bytes[4] != b'-'
            || bytes[7] != b'-'
            || !bytes.iter().enumerate().all(|(index, byte)| {
                index == 4 || index == 7 || byte.is_ascii_digit()
            })
        {
            return Err(TaskValidationError::InvalidDate);
        }

        let year = value[0..4].parse::<u32>().map_err(|_| TaskValidationError::InvalidDate)?;
        let month = value[5..7].parse::<u32>().map_err(|_| TaskValidationError::InvalidDate)?;
        let day = value[8..10].parse::<u32>().map_err(|_| TaskValidationError::InvalidDate)?;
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
        validate_task_description(self.description.as_deref())?;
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
        validate_task_description(self.description.as_deref())?;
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
        Ok(())
    }

    pub fn set_status(
        &mut self,
        status: TaskStatus,
        changed_at: &str,
    ) -> Result<(), TaskValidationError> {
        validate_utc_timestamp(changed_at)?;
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
            && self.due_date.as_ref().is_some_and(|due_date| due_date < today_local)
    }
}
