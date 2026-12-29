use serde::{Deserialize, Serialize};

use crate::domain::tasks::{
    validate_project_dates, validate_project_name, DateOnly, NewTask, ProjectStatus, TaskPriority,
    TaskStatus, TaskValidationError,
};

/// Application input for creating a project. Database-generated fields are deliberately absent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectInput {
    pub name: String,
    pub description: Option<String>,
    pub start_date: Option<DateOnly>,
    pub due_date: Option<DateOnly>,
}

impl CreateProjectInput {
    pub fn validate(&self) -> Result<(), TaskValidationError> {
        validate_project_name(&self.name)?;
        validate_project_dates(self.start_date.as_ref(), self.due_date.as_ref())
    }
}

/// Application input for creating a task. Transport and persistence-generated fields are absent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTaskInput {
    pub project_id: Option<i64>,
    pub title: String,
    pub description: Option<String>,
    pub priority: TaskPriority,
    pub due_date: Option<DateOnly>,
}

impl CreateTaskInput {
    pub fn to_domain(&self) -> NewTask {
        NewTask {
            project_id: self.project_id,
            title: self.title.clone(),
            description: self.description.clone(),
            priority: self.priority,
            due_date: self.due_date.clone(),
        }
    }

    pub fn validate(&self) -> Result<(), TaskValidationError> {
        self.to_domain().validate()
    }
}

/// Optional project status filter.
///
/// Archived projects are always excluded when `include_archived` is `false`, even when
/// `status` is `Some(ProjectStatus::Archived)`. When `include_archived` is `true`, archived
/// projects are eligible and the optional status filter is applied normally.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProjectFilter {
    pub status: Option<ProjectStatus>,
    /// Allows archived projects to be returned. If false, archived projects are excluded
    /// regardless of the requested status.
    pub include_archived: bool,
}

/// Scope for task queries. `Inbox` is distinct from `Any` (no project filter).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TaskProjectFilter {
    #[default]
    Any,
    Inbox,
    Project(i64),
}

/// Query filters used by task application use cases.
///
/// Archived tasks are always excluded when `include_archived` is `false`. When it is `true`,
/// archived tasks become eligible and the optional task-status, priority, and project filters
/// are applied normally. Archival is independent of `TaskStatus` and is not a status value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TaskFilter {
    pub project: TaskProjectFilter,
    pub status: Option<TaskStatus>,
    pub priority: Option<TaskPriority>,
    /// Allows archived tasks to be returned. If false, archived tasks are excluded
    /// regardless of the requested status.
    pub include_archived: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_project_input_reuses_domain_validation() {
        let valid = CreateProjectInput {
            name: "PersonalOS".to_owned(),
            description: None,
            start_date: Some(DateOnly::parse("2026-12-01").expect("valid start date")),
            due_date: Some(DateOnly::parse("2026-12-31").expect("valid due date")),
        };
        assert!(valid.validate().is_ok());

        let invalid = CreateProjectInput {
            name: "   ".to_owned(),
            description: None,
            start_date: None,
            due_date: None,
        };
        assert_eq!(
            invalid.validate(),
            Err(TaskValidationError::EmptyProjectName)
        );
    }

    #[test]
    fn create_task_input_maps_to_domain_input_and_reuses_validation() {
        let input = CreateTaskInput {
            project_id: None,
            title: "Prepare milestone".to_owned(),
            description: Some("M2.3 work".to_owned()),
            priority: TaskPriority::High,
            due_date: Some(DateOnly::parse("2026-12-31").expect("valid due date")),
        };

        assert!(input.validate().is_ok());
        let domain_input = input.to_domain();
        assert_eq!(domain_input.title, "Prepare milestone");
        assert_eq!(domain_input.project_id, None);
        assert_eq!(domain_input.priority, TaskPriority::High);
    }

    #[test]
    fn task_filter_distinguishes_inbox_from_unfiltered_tasks() {
        assert_ne!(TaskProjectFilter::Any, TaskProjectFilter::Inbox);
        assert_eq!(TaskFilter::default().project, TaskProjectFilter::Any);
        assert!(!TaskFilter::default().include_archived);
        assert!(!ProjectFilter::default().include_archived);
    }
}
