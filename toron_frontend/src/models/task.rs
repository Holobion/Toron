use super::{
    LocalDate, TaskDescription, TaskId, TaskPriority, TaskSchedule, TaskStatus, TaskTitle,
    Timestamp,
};

#[derive(Clone, Debug, PartialEq)]
pub enum SyncStatus {
    Pending,
    Synced,
    #[allow(dead_code)]
    Failed,
}

/// A task as stored and shown; `deleted_at` is set once the task is soft deleted.
#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub id: TaskId,
    pub title: TaskTitle,
    pub description: TaskDescription,
    pub status: TaskStatus,
    pub schedule: TaskSchedule,
    pub priority: TaskPriority,
    /// When the user gave the task up. Finishing the task anyway takes precedence.
    pub abandoned_at: Option<Timestamp>,
    /// The day the task was first planned for, once it was carried over to a later one.
    pub carried_from: Option<LocalDate>,
    /// When the user sorted the task after capturing it; `None` while it is still to be sorted.
    pub triaged_at: Option<Timestamp>,
    /// Since when the user wants to deepen the task; `None` unless it is marked so.
    pub to_deepen_since: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub sync_status: SyncStatus,
}

impl Task {
    /// Returns whether the task has been soft deleted.
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    /// Returns whether the user gave the task up before finishing it.
    pub fn is_abandoned(&self) -> bool {
        self.abandoned_at.is_some() && !self.status.is_done()
    }

    /// Returns whether the task is still to be done: neither finished nor abandoned.
    pub fn is_open(&self) -> bool {
        self.abandoned_at.is_none() && !self.status.is_done()
    }

    /// Returns whether the task is open and marked "to deepen".
    pub fn is_to_deepen(&self) -> bool {
        self.to_deepen_since.is_some() && self.is_open()
    }

    /// Returns whether the task is open although its last day is before `today`.
    pub fn is_late(&self, today: LocalDate) -> bool {
        self.is_open() && self.schedule.last_day().is_some_and(|day| day < today)
    }
}

/// The validated input needed to create a task.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub struct NewTask {
    pub title: TaskTitle,
    pub description: TaskDescription,
    pub schedule: TaskSchedule,
    pub priority: TaskPriority,
}

#[allow(dead_code)]
impl NewTask {
    /// Builds a [`NewTask`] with an empty description no date and
    /// the default priority.
    pub fn titled(title: TaskTitle) -> Self {
        Self {
            title,
            description: TaskDescription::default(),
            schedule: TaskSchedule::default(),
            priority: TaskPriority::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_late(status: TaskStatus, schedule: &str) -> bool {
        let task = Task {
            id: TaskId::parse("t").expect("id"),
            title: TaskTitle::parse("t").expect("title"),
            description: TaskDescription::default(),
            status,
            schedule: TaskSchedule::parse(schedule).expect(schedule),
            priority: TaskPriority::default(),
            abandoned_at: None,
            carried_from: None,
            triaged_at: None,
            to_deepen_since: None,
            created_at: Timestamp::from_millis(1),
            updated_at: Timestamp::from_millis(1),
            deleted_at: None,
            sync_status: SyncStatus::Synced,
        };
        task.is_late(LocalDate::parse("2027-01-02").expect("date"))
    }

    #[test]
    fn a_task_is_late_from_the_day_after_its_last_day() {
        assert!(is_late(TaskStatus::Todo, "deadline:2027-01-01"));
        assert!(!is_late(TaskStatus::Done, "deadline:2027-01-01"));
        for schedule in [
            "deadline:2027-01-02",
            "at:2027-01-02T00:00",
            "window:2027-01-01T10:00/2027-01-02T10:00",
            "whenever",
        ] {
            assert!(!is_late(TaskStatus::Todo, schedule), "{schedule}");
        }
    }
}
