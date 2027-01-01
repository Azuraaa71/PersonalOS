use thiserror::Error;

use super::{DateOnly, ProjectStatus, Task};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TaskValidationError {
    #[error("A project name is required.")]
    EmptyProjectName,
    #[error("A task title is required.")]
    EmptyTaskTitle,
    #[error("The identifier must be a positive integer.")]
    InvalidId,
    #[error("The date must be a valid ISO date (YYYY-MM-DD).")]
    InvalidDate,
    #[error("The project due date cannot be earlier than its start date.")]
    ProjectDueBeforeStart,
    #[error("The timestamp must be a non-empty UTC timestamp ending in Z.")]
    InvalidTimestamp,
    #[error("The project archive state is inconsistent.")]
    InvalidArchiveState,
    #[error("The task completion state is inconsistent.")]
    InvalidCompletionState,
    #[error("The selected project does not exist.")]
    ProjectNotFound,
    #[error("New tasks cannot be assigned to an archived project.")]
    ArchivedProject,
    #[error("The project is not archived.")]
    ProjectNotArchived,
    #[error("The task is not archived.")]
    TaskNotArchived,
    #[error("Archived tasks must be restored before changing their status.")]
    TaskArchived,
    #[error("The project is already archived.")]
    ProjectAlreadyArchived,
    #[error("The task is already archived.")]
    TaskAlreadyArchived,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectProgress {
    pub completed_tasks: u32,
    pub total_tasks: u32,
    pub percentage: u8,
}

pub fn validate_project_name(name: &str) -> Result<(), TaskValidationError> {
    if name.trim().is_empty() {
        return Err(TaskValidationError::EmptyProjectName);
    }
    Ok(())
}

pub fn validate_task_title(title: &str) -> Result<(), TaskValidationError> {
    if title.trim().is_empty() {
        return Err(TaskValidationError::EmptyTaskTitle);
    }
    Ok(())
}

pub fn validate_project_dates(
    start_date: Option<&DateOnly>,
    due_date: Option<&DateOnly>,
) -> Result<(), TaskValidationError> {
    if start_date
        .zip(due_date)
        .is_some_and(|(start, due)| due < start)
    {
        return Err(TaskValidationError::ProjectDueBeforeStart);
    }
    Ok(())
}

pub fn validate_utc_timestamp(timestamp: &str) -> Result<(), TaskValidationError> {
    let Some((date, time)) = timestamp
        .strip_suffix('Z')
        .and_then(|value| value.split_once('T'))
    else {
        return Err(TaskValidationError::InvalidTimestamp);
    };
    DateOnly::parse(date.to_owned()).map_err(|_| TaskValidationError::InvalidTimestamp)?;

    let mut parts = time.split(':');
    let (Some(hour), Some(minute), Some(second), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(TaskValidationError::InvalidTimestamp);
    };
    let (seconds, fraction, has_fraction) = match second.split_once('.') {
        Some((seconds, fraction)) => (seconds, fraction, true),
        None => (second, "", false),
    };
    let valid_fraction = !has_fraction
        || (!fraction.is_empty()
            && fraction.len() <= 9
            && fraction.bytes().all(|byte| byte.is_ascii_digit()));
    let valid_width = hour.len() == 2 && minute.len() == 2 && seconds.len() == 2;
    let valid_clock = valid_width
        && hour.parse::<u32>().is_ok_and(|value| value <= 23)
        && minute.parse::<u32>().is_ok_and(|value| value <= 59)
        && seconds.parse::<u32>().is_ok_and(|value| value <= 59);

    if !valid_clock || !valid_fraction {
        return Err(TaskValidationError::InvalidTimestamp);
    }
    Ok(())
}

pub fn validate_task_assignment(
    project_id: Option<i64>,
    project_status: Option<ProjectStatus>,
) -> Result<(), TaskValidationError> {
    match (project_id, project_status) {
        (None, _) => Ok(()),
        (Some(id), Some(status)) if id > 0 && status != ProjectStatus::Archived => Ok(()),
        (Some(_), None) => Err(TaskValidationError::ProjectNotFound),
        (Some(_), Some(ProjectStatus::Archived)) => Err(TaskValidationError::ArchivedProject),
        _ => Err(TaskValidationError::InvalidId),
    }
}

pub fn calculate_project_progress(tasks: &[Task]) -> ProjectProgress {
    let active_tasks: Vec<&Task> = tasks
        .iter()
        .filter(|task| task.archived_at.is_none())
        .collect();
    let total_tasks = active_tasks.len() as u32;
    let completed_tasks = active_tasks
        .iter()
        .filter(|task| task.status == super::TaskStatus::Completed)
        .count() as u32;
    let percentage = if total_tasks == 0 {
        0
    } else {
        ((completed_tasks * 100) / total_tasks) as u8
    };

    ProjectProgress {
        completed_tasks,
        total_tasks,
        percentage,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::tasks::{DateOnly, Task, TaskPriority, TaskStatus};

    fn task(id: i64, status: TaskStatus, archived_at: Option<&str>) -> Task {
        Task {
            id,
            project_id: Some(1),
            title: format!("Task {id}"),
            description: None,
            status,
            priority: TaskPriority::Medium,
            due_date: None,
            completed_at: if status == TaskStatus::Completed {
                Some("2026-12-29T10:00:00Z".to_owned())
            } else {
                None
            },
            archived_at: archived_at.map(str::to_owned),
            created_at: "2026-12-29T09:00:00Z".to_owned(),
            updated_at: "2026-12-29T10:00:00Z".to_owned(),
        }
    }

    #[test]
    fn project_progress_ignores_archived_tasks_and_handles_empty_projects() {
        let empty = calculate_project_progress(&[]);
        assert_eq!(empty.percentage, 0);

        let progress = calculate_project_progress(&[
            task(1, TaskStatus::Completed, None),
            task(2, TaskStatus::Todo, None),
            task(3, TaskStatus::Completed, Some("2026-12-29T10:00:00Z")),
        ]);
        assert_eq!(progress.total_tasks, 2);
        assert_eq!(progress.completed_tasks, 1);
        assert_eq!(progress.percentage, 50);
    }

    #[test]
    fn project_dates_cannot_end_before_the_start() {
        let start = DateOnly::parse("2026-12-20").expect("valid start date");
        let due = DateOnly::parse("2026-12-19").expect("valid due date");
        assert_eq!(
            validate_project_dates(Some(&start), Some(&due)),
            Err(TaskValidationError::ProjectDueBeforeStart)
        );
    }

    #[test]
    fn task_assignment_allows_inbox_and_rejects_archived_or_missing_projects() {
        assert!(validate_task_assignment(None, None).is_ok());
        assert!(validate_task_assignment(None, Some(ProjectStatus::Archived)).is_ok());
        assert_eq!(
            validate_task_assignment(Some(9), None),
            Err(TaskValidationError::ProjectNotFound)
        );
        assert_eq!(
            validate_task_assignment(Some(9), Some(ProjectStatus::Archived)),
            Err(TaskValidationError::ArchivedProject)
        );
    }

    #[test]
    fn utc_timestamps_require_a_valid_utc_date_and_clock() {
        assert!(validate_utc_timestamp("2026-12-29T10:30:45.123Z").is_ok());
        assert!(validate_utc_timestamp("2026-02-30T10:30:45Z").is_err());
        assert!(validate_utc_timestamp("2026-12-29T25:30:45Z").is_err());
        assert!(validate_utc_timestamp("2026-12-29T10:30:45+07:00").is_err());
    }
}
