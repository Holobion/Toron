use super::Clock;
use crate::{
    models::{DailyPlan, LocalDate, Timestamp, UserId},
    repositories::DailyPlanRepository,
    storage::StorageError,
};

/// Daily planning use cases of one user. Every decision is stored as soon as it is made, so a
/// planning left midway loses nothing.
pub struct PlanningService<R, C> {
    owner: UserId,
    repository: R,
    clock: C,
}

impl<R, C> PlanningService<R, C>
where
    R: DailyPlanRepository,
    C: Clock,
{
    pub fn new(owner: UserId, repository: R, clock: C) -> Self {
        Self {
            owner,
            repository,
            clock,
        }
    }

    /// Returns when the new captures were last sorted, for any day, or `None` when they never were.
    pub fn last_triage(&self) -> Result<Option<Timestamp>, StorageError> {
        let plans = self.repository.list()?;
        Ok(plans.iter().filter_map(|plan| plan.triaged_at).max())
    }

    /// Records, in the plan of `day`, that every capture made until now is sorted.
    ///
    /// Returns a [`StorageError`] when the plan cannot be stored.
    pub fn finish_triage(&mut self, day: LocalDate) -> Result<DailyPlan, StorageError> {
        self.change(day, |plan, now| plan.triaged_at = Some(now))
    }

    fn change(
        &mut self,
        day: LocalDate,
        apply: impl FnOnce(&mut DailyPlan, Timestamp),
    ) -> Result<DailyPlan, StorageError> {
        let now = self.clock.now();
        let mut plan = self
            .repository
            .list()?
            .into_iter()
            .find(|plan| plan.day == day)
            .unwrap_or_else(|| DailyPlan::new(&self.owner, day, now));
        apply(&mut plan, now);
        plan.updated_at = now.max(plan.created_at);
        self.repository.save(plan)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{repositories::MockDailyPlanRepository, services::StepClock};

    fn service() -> PlanningService<MockDailyPlanRepository, StepClock> {
        PlanningService::new(
            UserId::parse("99999999-9999-4999-8999-999999999999").expect("owner"),
            MockDailyPlanRepository::default(),
            StepClock::starting_at(100),
        )
    }

    fn day(raw: &str) -> LocalDate {
        LocalDate::parse(raw).expect("day")
    }

    #[test]
    fn the_last_triage_is_the_latest_of_any_day() {
        let mut service = service();
        assert_eq!(service.last_triage(), Ok(None));
        service.finish_triage(day("2027-01-03")).expect("stored");
        service.finish_triage(day("2027-01-02")).expect("stored");
        assert_eq!(service.last_triage(), Ok(Some(Timestamp::from_millis(101))));
    }

    #[test]
    fn a_day_keeps_one_plan() {
        let mut service = service();
        let first = service.finish_triage(day("2027-01-03")).expect("stored");
        let second = service.finish_triage(day("2027-01-03")).expect("stored");
        assert_eq!(first.id, second.id);
        assert_eq!(second.created_at, first.created_at);
        assert_eq!(service.repository.list().expect("plans"), vec![second]);
    }
}
