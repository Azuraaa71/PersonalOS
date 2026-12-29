use crate::domain::tasks::{
    validate_task_assignment, NewTask, ProjectStatus, Task, TaskValidationError,
};

pub fn validate_new_task(
    task: &NewTask,
    assigned_project_status: Option<ProjectStatus>,
) -> Result<(), TaskValidationError> {
    task.validate()?;
    validate_task_assignment(task.project_id, assigned_project_status)
}

pub fn set_task_status(
    task: &mut Task,
    status: crate::domain::tasks::TaskStatus,
    changed_at: &str,
) -> Result<(), TaskValidationError> {
    task.set_status(status, changed_at)
}

pub fn archive_task(task: &mut Task, archived_at: &str) -> Result<(), TaskValidationError> {
    task.archive(archived_at)
}

pub fn unarchive_task(task: &mut Task, updated_at: &str) -> Result<(), TaskValidationError> {
    task.unarchive(updated_at)
}

pub fn task_is_overdue(task: &Task, today_local: &crate::domain::tasks::DateOnly) -> bool {
    task.is_overdue(today_local)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::tasks::{DateOnly, TaskPriority, TaskStatus};

    fn new_task(project_id: Option<i64>) -> NewTask {
        NewTask {
            project_id,
            title: "Prepare milestone".to_owned(),
            description: None,
            priority: TaskPriority::High,
            due_date: None,
        }
    }

    fn task() -> Task {
        Task {
            id: 7,
            project_id: None,
            title: "Prepare milestone".to_owned(),
            description: None,
            status: TaskStatus::Todo,
            priority: TaskPriority::High,
            due_date: Some(DateOnly::parse("2026-12-28").expect("valid date")),
            completed_at: None,
            archived_at: None,
            created_at: "2026-12-29T09:00:00Z".to_owned(),
            updated_at: "2026-12-29T09:00:00Z".to_owned(),
        }
    }

    #[test]
    fn inbox_tasks_are_valid_without_a_project() {
        assert!(validate_new_task(&new_task(None), None).is_ok());
    }

    #[test]
    fn tasks_cannot_be_assigned_to_archived_projects() {
        assert_eq!(
            validate_new_task(&new_task(Some(3)), Some(ProjectStatus::Archived)),
            Err(TaskValidationError::ArchivedProject)
        );
    }

    #[test]
    fn completed_tasks_are_not_overdue() {
        let mut task = task();
        task.set_status(TaskStatus::Completed, "2026-12-29T10:00:00Z")
            .expect("complete");
        let today = DateOnly::parse("2026-12-29").expect("today");
        assert!(!task_is_overdue(&task, &today));
    }

    #[test]
    fn overdue_uses_local_calendar_date_and_ignores_archived_tasks() {
        let task = task();
        let today = DateOnly::parse("2026-12-29").expect("today");
        assert!(task_is_overdue(&task, &today));

        let mut archived = task;
        archived.archive("2026-12-29T10:00:00Z").expect("archive");
        assert!(!task_is_overdue(&archived, &today));
    }
}
