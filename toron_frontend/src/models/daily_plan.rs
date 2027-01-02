use super::{DailyPlanId, LocalDate, TaskId, Timestamp, UserId};

/// The planning of one local day: what the daily ritual has settled for it. There is at most one
/// per user and day.
#[derive(Clone, Debug, PartialEq)]
pub struct DailyPlan {
    pub id: DailyPlanId,
    pub day: LocalDate,
    /// When the new captures were last sorted; later captures are still to be sorted.
    pub triaged_at: Option<Timestamp>,
    /// The most important task of the day.
    pub top_task_id: Option<TaskId>,
    /// When the planning of the day was finished.
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl DailyPlan {
    /// Builds the plan of `owner` for `day`, created at `now`, with nothing settled yet.
    pub fn new(owner: &UserId, day: LocalDate, now: Timestamp) -> Self {
        Self {
            id: DailyPlanId::for_day(owner, day),
            day,
            triaged_at: None,
            top_task_id: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Returns whether the planning of the day was finished.
    pub fn is_completed(&self) -> bool {
        self.completed_at.is_some()
    }
}
