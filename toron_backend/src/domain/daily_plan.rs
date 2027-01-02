use super::{DailyPlanId, LocalDate, TaskId, Timestamp, UserId};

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

impl DailyPlan {
    /// Returns this plan completed by `stored`, the same plan as another device saved it: what
    /// this one leaves empty keeps its stored value, and the dates cover both versions.
    pub fn merged_with(self, stored: &Self) -> Self {
        Self {
            triaged_at: self.triaged_at.max(stored.triaged_at),
            top_task_id: self.top_task_id.or(stored.top_task_id),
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
}
