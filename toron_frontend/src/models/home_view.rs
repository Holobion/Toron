use super::{DaySlot, LocalDate, Task, TaskFilter};

/// What the home page shows.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum HomeView {
    /// The plan of the day.
    #[default]
    Today,
    /// The tasks of a status.
    List(TaskFilter),
}

impl HomeView {
    /// Every view, in the order they are offered.
    pub const ALL: [Self; 5] = [
        Self::Today,
        Self::List(TaskFilter::Active),
        Self::List(TaskFilter::Backlog),
        Self::List(TaskFilter::Done),
        Self::List(TaskFilter::Abandoned),
    ];

    /// Returns the views to offer for `tasks` when `self` is shown: the abandoned tasks are only
    /// offered when there are some.
    pub fn offered(self, tasks: &[Task]) -> Vec<Self> {
        let abandoned = Self::List(TaskFilter::Abandoned);
        let has_abandoned = tasks.iter().any(Task::is_abandoned);
        Self::ALL
            .into_iter()
            .filter(|view| *view != abandoned || has_abandoned || self == abandoned)
            .collect()
    }

    /// Returns the view in which `task`, just captured on the day `today`, is visible.
    pub fn showing_captured(task: &Task, today: LocalDate) -> Self {
        match DaySlot::of(task, today) {
            Some(DaySlot::Today | DaySlot::Upcoming) => Self::Today,
            Some(DaySlot::Undated) | None => Self::List(TaskFilter::Backlog),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{
        SyncStatus, TaskDescription, TaskId, TaskPriority, TaskSchedule, TaskStatus, TaskTitle,
        Timestamp,
    };

    fn view_after_capturing(schedule: &str) -> HomeView {
        let captured = Task {
            id: TaskId::parse("t").expect("id"),
            title: TaskTitle::parse("t").expect("title"),
            description: TaskDescription::default(),
            status: TaskStatus::Backlog,
            schedule: TaskSchedule::parse(schedule).expect(schedule),
            priority: TaskPriority::default(),
            abandoned_at: None,
            carried_from: None,
            triaged_at: None,
            to_deepen_since: None,
            created_at: Timestamp::from_millis(1),
            updated_at: Timestamp::from_millis(1),
            deleted_at: None,
            sync_status: SyncStatus::Pending,
        };
        let today = LocalDate::parse("2027-01-02").expect("date");
        HomeView::showing_captured(&captured, today)
    }

    #[test]
    fn a_captured_task_is_shown_where_it_lands() {
        for schedule in ["at:2027-01-02T14:00", "deadline:2027-01-09"] {
            assert_eq!(view_after_capturing(schedule), HomeView::Today);
        }
        for schedule in ["whenever", "deadline:2027-02-01"] {
            assert_eq!(
                view_after_capturing(schedule),
                HomeView::List(TaskFilter::Backlog)
            );
        }
    }

    #[test]
    fn today_is_offered_first_and_by_default() {
        assert_eq!(HomeView::default(), HomeView::Today);
        assert_eq!(HomeView::ALL[0], HomeView::Today);
    }
}
