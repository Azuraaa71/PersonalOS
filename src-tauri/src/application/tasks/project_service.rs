use crate::domain::tasks::{
    calculate_project_progress, validate_project_dates, validate_project_name,
    Project, ProjectProgress, Task, TaskValidationError,
};

pub fn validate_new_project(
    name: &str,
    start_date: Option<&crate::domain::tasks::DateOnly>,
    due_date: Option<&crate::domain::tasks::DateOnly>,
) -> Result<(), TaskValidationError> {
    validate_project_name(name)?;
    validate_project_dates(start_date, due_date)
}

pub fn progress_for_tasks(tasks: &[Task]) -> ProjectProgress {
    calculate_project_progress(tasks)
}

pub fn archive_project(
    project: &mut Project,
    archived_at: &str,
) -> Result<(), TaskValidationError> {
    project.archive(archived_at)
}

pub fn restore_project(
    project: &mut Project,
    updated_at: &str,
) -> Result<(), TaskValidationError> {
    project.restore(updated_at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::tasks::{ProjectStatus};

    fn project() -> Project {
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
    fn project_archive_and_restore_are_explicit_transitions() {
        let mut project = project();
        archive_project(&mut project, "2026-12-29T10:00:00Z").expect("archive");
        assert_eq!(project.status, ProjectStatus::Archived);
        assert!(project.archived_at.is_some());

        restore_project(&mut project, "2026-12-29T11:00:00Z").expect("restore");
        assert_eq!(project.status, ProjectStatus::Active);
        assert!(project.archived_at.is_none());
    }

    #[test]
    fn archived_project_cannot_be_marked_completed() {
        let mut project = project();
        archive_project(&mut project, "2026-12-29T10:00:00Z").expect("archive");
        assert_eq!(
            project.mark_completed("2026-12-29T11:00:00Z"),
            Err(TaskValidationError::ArchivedProject)
        );
    }
}
