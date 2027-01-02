use super::{Change, DailyPlanId, LocalDate, TaskId, Timestamp, UserId};

/// The planning of one local day by its owner: what the daily ritual has settled for it.
///
/// There is at most one plan per owner and day, which its id is derived from
/// ([`DailyPlanId::for_day`]). Plans are never deleted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DailyPlan {
    pub id: DailyPlanId,
    pub owner_id: UserId,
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

/// A partial change to a daily plan: only the fields that are `Some`, or not [`Change::Keep`],
/// change.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DailyPlanChanges {
    pub triaged_at: Option<Timestamp>,
    pub top_task_id: Change<TaskId>,
    pub completed_at: Option<Timestamp>,
}

impl DailyPlan {
    /// Returns this plan with `changes`, decided at `updated_at`. A change older than the plan
    /// never replaces a newer decision: dates do not go back, and the most important task is the
    /// latest one chosen.
    pub fn with_changes(self, changes: &DailyPlanChanges, updated_at: Timestamp) -> Self {
        let is_latest = updated_at >= self.updated_at;
        let top_task_id = if is_latest || self.top_task_id.is_none() {
            changes.top_task_id.applied_to(self.top_task_id)
        } else {
            self.top_task_id
        };
        Self {
            triaged_at: self.triaged_at.max(changes.triaged_at),
            top_task_id,
            completed_at: self.completed_at.max(changes.completed_at),
            updated_at: self.updated_at.max(updated_at),
            ..self
        }
    }

    /// Returns this plan merged with `stored`, the same plan as another device saved it: what
    /// one leaves empty keeps the value of the other, the dates cover both versions, and the most
    /// important task is the one of the latest version.
    pub fn merged_with(self, stored: &Self) -> Self {
        let top_task_id = if self.updated_at >= stored.updated_at {
            self.top_task_id.or(stored.top_task_id)
        } else {
            stored.top_task_id.or(self.top_task_id)
        };
        Self {
            triaged_at: self.triaged_at.max(stored.triaged_at),
            top_task_id,
            completed_at: self.completed_at.max(stored.completed_at),
            created_at: self.created_at.min(stored.created_at),
            updated_at: self.updated_at.max(stored.updated_at),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(raw: &str) -> Timestamp {
        Timestamp::parse(raw).expect("timestamp")
    }

    fn plan(triaged_at: Option<&str>, created_at: &str, updated_at: &str) -> DailyPlan {
        let owner_id = UserId::parse("0f8e4d2c-3b1a-4e5f-8a7b-9c6d5e4f3a21").expect("id");
        let day = LocalDate::parse("2027-01-03").expect("day");
        DailyPlan {
            id: DailyPlanId::for_day(owner_id, day),
            owner_id,
            day,
            triaged_at: triaged_at.map(at),
            top_task_id: None,
            completed_at: None,
            created_at: at(created_at),
            updated_at: at(updated_at),
        }
    }

    #[test]
    fn merging_keeps_what_either_device_settled() {
        let stored = plan(
            Some("2027-01-02T19:00:00Z"),
            "2027-01-02T18:30:00Z",
            "2027-01-02T19:00:00Z",
        );
        let late = plan(None, "2027-01-02T18:00:00Z", "2027-01-02T18:10:00Z");

        let merged = late.merged_with(&stored);

        assert_eq!(merged.triaged_at, Some(at("2027-01-02T19:00:00Z")));
        assert_eq!(merged.created_at, at("2027-01-02T18:00:00Z"));
        assert_eq!(merged.updated_at, at("2027-01-02T19:00:00Z"));
    }

    #[test]
    fn the_latest_choice_of_a_most_important_task_wins() {
        let task = |raw| Some(TaskId::parse(raw).expect("id"));
        let first = task("11111111-1111-4111-8111-111111111111");
        let second = task("22222222-2222-4222-8222-222222222222");
        let early = DailyPlan {
            top_task_id: first,
            ..plan(None, "2027-01-02T18:00:00Z", "2027-01-02T18:10:00Z")
        };
        let recent = DailyPlan {
            top_task_id: second,
            ..plan(None, "2027-01-02T18:30:00Z", "2027-01-02T19:00:00Z")
        };
        assert_eq!(early.clone().merged_with(&recent).top_task_id, second);
        assert_eq!(recent.clone().merged_with(&early).top_task_id, second);
        let undecided = DailyPlan {
            top_task_id: None,
            ..recent
        };
        assert_eq!(undecided.merged_with(&early).top_task_id, first);
    }
}
