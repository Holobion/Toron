use thiserror::Error;

use super::{
    Change, LocalDate, TaskDescription, TaskId, TaskPriority, TaskSchedule, TaskStatus, TaskTitle,
    Timestamp, UserId,
};

/// A task as stored on the server; `deleted_at` is set once it is soft deleted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Task {
    pub id: TaskId,
    pub owner_id: UserId,
    pub title: TaskTitle,
    pub description: TaskDescription,
    pub status: TaskStatus,
    pub schedule: TaskSchedule,
    pub priority: TaskPriority,
    /// When the user gave the task up; `None` unless it is abandoned.
    pub abandoned_at: Option<Timestamp>,
    /// The day the task was first planned for, once it was carried over to a later one.
    pub carried_from: Option<LocalDate>,
    /// When the user sorted the captured task; `None` while it is still to be sorted.
    pub triaged_at: Option<Timestamp>,
    /// Since when the user wants to deepen the task; `None` unless it is marked so.
    pub to_deepen_since: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

/// Reason a change would leave a record with inconsistent timestamps.
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
#[error("must not be earlier than created_at")]
pub struct UpdatedBeforeCreated;

/// A partial change to a task: only the fields that are `Some`, or not [`Change::Keep`], change.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TaskChanges {
    pub title: Option<TaskTitle>,
    pub description: Option<TaskDescription>,
    pub status: Option<TaskStatus>,
    pub schedule: Option<TaskSchedule>,
    pub priority: Option<TaskPriority>,
    pub abandoned_at: Change<Timestamp>,
    pub carried_from: Change<LocalDate>,
    pub triaged_at: Option<Timestamp>,
    pub to_deepen_since: Change<Timestamp>,
}

impl Task {
    /// Returns whether the task has been soft deleted.
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    /// Returns the task with `changes` applied and `updated_at` set.
    ///
    /// Returns [`UpdatedBeforeCreated`] when `updated_at` is earlier than `created_at`.
    pub fn with_changes(
        mut self,
        changes: TaskChanges,
        updated_at: Timestamp,
    ) -> Result<Self, UpdatedBeforeCreated> {
        if updated_at < self.created_at {
            return Err(UpdatedBeforeCreated);
        }
        if let Some(title) = changes.title {
            self.title = title;
        }
        if let Some(description) = changes.description {
            self.description = description;
        }
        if let Some(status) = changes.status {
            self.status = status;
        }
        if let Some(schedule) = changes.schedule {
            self.schedule = schedule;
        }
        if let Some(priority) = changes.priority {
            self.priority = priority;
        }
        self.abandoned_at = changes.abandoned_at.applied_to(self.abandoned_at);
        self.carried_from = changes.carried_from.applied_to(self.carried_from);
        self.triaged_at = self.triaged_at.max(changes.triaged_at);
        self.to_deepen_since = changes.to_deepen_since.applied_to(self.to_deepen_since);
        self.updated_at = updated_at;
        Ok(self)
    }
}

impl TaskChanges {
    /// Returns whether no field would change.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(raw: &str) -> Timestamp {
        Timestamp::parse(raw).expect("timestamp")
    }

    fn task() -> Task {
        Task {
            id: TaskId::parse("6f1c9a5e-7a43-4c1e-9d55-0d3c6f2a8b11").expect("id"),
            owner_id: UserId::parse("0f8e4d2c-3b1a-4e5f-8a7b-9c6d5e4f3a21").expect("id"),
            title: TaskTitle::parse("Write").expect("title"),
            description: TaskDescription::default(),
            status: TaskStatus::Backlog,
            schedule: TaskSchedule::Whenever,
            priority: TaskPriority::P2,
            abandoned_at: None,
            carried_from: None,
            triaged_at: None,
            to_deepen_since: None,
            created_at: at("2026-01-01T10:00:00Z"),
            updated_at: at("2026-01-01T10:00:00Z"),
            deleted_at: None,
        }
    }

    #[test]
    fn applies_only_the_given_changes() {
        let changes = TaskChanges {
            status: Some(TaskStatus::Doing),
            ..TaskChanges::default()
        };
        let changed = task()
            .with_changes(changes, at("2026-01-02T10:00:00Z"))
            .expect("valid change");
        assert_eq!(changed.status, TaskStatus::Doing);
        assert_eq!(changed.title.as_str(), "Write");
        assert_eq!(changed.schedule, TaskSchedule::Whenever);
        assert_eq!(changed.priority, TaskPriority::P2);
        assert_eq!(changed.updated_at, at("2026-01-02T10:00:00Z"));
    }

    #[test]
    fn abandoning_keeps_the_status_and_can_be_undone() {
        let abandon = TaskChanges {
            abandoned_at: Change::Set(at("2026-01-02T10:00:00Z")),
            ..TaskChanges::default()
        };
        let resume = TaskChanges {
            abandoned_at: Change::Clear,
            ..TaskChanges::default()
        };
        let abandoned = task()
            .with_changes(abandon, at("2026-01-02T10:00:00Z"))
            .expect("valid change");
        assert_eq!(abandoned.abandoned_at, Some(at("2026-01-02T10:00:00Z")));
        assert_eq!(abandoned.status, TaskStatus::Backlog);
        let resumed = abandoned
            .with_changes(resume, at("2026-01-03T10:00:00Z"))
            .expect("valid change");
        assert_eq!(resumed.abandoned_at, None);
    }

    #[test]
    fn refuses_an_update_before_creation() {
        assert_eq!(
            task().with_changes(TaskChanges::default(), at("2025-12-31T10:00:00Z")),
            Err(UpdatedBeforeCreated)
        );
    }

    #[test]
    fn empty_changes_are_detected() {
        assert!(TaskChanges::default().is_empty());
        assert!(
            !TaskChanges {
                title: Some(TaskTitle::parse("x").expect("title")),
                ..TaskChanges::default()
            }
            .is_empty()
        );
    }
}
