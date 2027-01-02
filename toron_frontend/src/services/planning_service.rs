use super::Clock;
use crate::{
    models::{DailyPlan, LocalDate, TaskId, Timestamp, UserId},
    repositories::DailyPlanRepository,
    storage::StorageError,
};

/// Daily planning use cases of one user. Every decision is stored as soon as it is made, so a
/// planning left midway loses nothing. Making the same decision again stores nothing.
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

    /// Returns the plan of `day`, or `None` when nothing was settled for it yet.
    pub fn plan_of(&self, day: LocalDate) -> Result<Option<DailyPlan>, StorageError> {
        let plans = self.repository.list()?;
        Ok(plans.into_iter().find(|plan| plan.day == day))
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

    /// Makes the task `id` the most important one of `day`.
    ///
    /// Returns a [`StorageError`] when the plan cannot be stored.
    pub fn choose_top_task(
        &mut self,
        day: LocalDate,
        id: &TaskId,
    ) -> Result<DailyPlan, StorageError> {
        self.change(day, |plan, _| plan.top_task_id = Some(id.clone()))
    }

    /// Finishes the planning of `day`, with `top_task` as its most important task, or none when the
    /// day is empty.
    ///
    /// Returns a [`StorageError`] when the plan cannot be stored.
    pub fn complete(
        &mut self,
        day: LocalDate,
        top_task: Option<TaskId>,
    ) -> Result<DailyPlan, StorageError> {
        self.change(day, |plan, now| {
            plan.top_task_id = top_task;
            plan.completed_at = Some(now);
        })
    }

    fn change(
        &mut self,
        day: LocalDate,
        apply: impl FnOnce(&mut DailyPlan, Timestamp),
    ) -> Result<DailyPlan, StorageError> {
        let now = self.clock.now();
        let stored = self.plan_of(day)?;
        let mut plan = stored
            .clone()
            .unwrap_or_else(|| DailyPlan::new(&self.owner, day, now));
        apply(&mut plan, now);
        if stored.as_ref() == Some(&plan) {
            return Ok(plan);
        }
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
    fn the_ritual_settles_the_plan_step_by_step() {
        let mut service = service();
        let (monday, tuesday) = (day("2027-01-04"), day("2027-01-05"));
        assert_eq!(service.plan_of(monday), Ok(None));
        let (first, second) = (
            TaskId::parse("11111111-1111-4111-8111-111111111111").expect("id"),
            TaskId::parse("22222222-2222-4222-8222-222222222222").expect("id"),
        );
        service.finish_triage(monday).expect("stored");
        let chosen = service.choose_top_task(monday, &first).expect("stored");
        assert_eq!(chosen.top_task_id, Some(first));
        assert!(chosen.triaged_at.is_some() && !chosen.is_completed());
        let completed = service
            .complete(monday, Some(second.clone()))
            .expect("stored");
        assert_eq!(completed.top_task_id, Some(second));
        assert!(completed.is_completed());
        assert_eq!(service.plan_of(monday), Ok(Some(completed)));
        assert_eq!(service.plan_of(tuesday), Ok(None));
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

    #[test]
    fn choosing_the_same_most_important_task_again_changes_nothing() {
        let mut service = service();
        let id = TaskId::parse("11111111-1111-4111-8111-111111111111").expect("id");
        let chosen = service.choose_top_task(day("2027-01-04"), &id);
        assert_eq!(service.choose_top_task(day("2027-01-04"), &id), chosen);
    }
}
