use std::sync::Arc;

use super::{Clock, Entity, ServiceError};
use crate::{
    domain::{Change, DailyPlan, DailyPlanId, LocalDate, TaskId, Timestamp, UserId},
    repositories::{DailyPlanRepository, TaskRepository, WriteOutcome},
};

/// A daily plan as uploaded by a client. Its owner is the authenticated user, passed separately.
/// What is `None` keeps its stored value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DailyPlanDraft {
    pub day: LocalDate,
    pub triaged_at: Option<Timestamp>,
    pub top_task_id: Option<TaskId>,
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

/// Daily plan write use cases applied to uploaded client changes, on behalf of one user.
#[derive(Clone)]
pub struct DailyPlanService {
    plans: Arc<dyn DailyPlanRepository>,
    tasks: Arc<dyn TaskRepository>,
    clock: Arc<dyn Clock>,
}

impl DailyPlanService {
    pub fn new(
        plans: Arc<dyn DailyPlanRepository>,
        tasks: Arc<dyn TaskRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            plans,
            tasks,
            clock,
        }
    }

    /// Creates the plan `id` of `owner`, or merges `draft` into it when another device created it
    /// first (see [`DailyPlan::merged_with`]).
    ///
    /// Returns [`ServiceError::Validation`] when `id` is not the one derived from `owner` and the
    /// day, when `updated_at` is before `created_at`, or when the most important task is not one of
    /// `owner`.
    pub async fn put(
        &self,
        owner: UserId,
        id: DailyPlanId,
        draft: DailyPlanDraft,
    ) -> Result<DailyPlan, ServiceError> {
        if id != DailyPlanId::for_day(owner, draft.day) {
            return Err(ServiceError::invalid(
                "day",
                "does not match the id of the plan",
            ));
        }
        if draft.updated_at < draft.created_at {
            return Err(ServiceError::invalid(
                "updated_at",
                "must not be earlier than created_at",
            ));
        }
        self.check_top_task(owner, draft.top_task_id).await?;
        let plan = DailyPlan {
            id,
            owner_id: owner,
            day: draft.day,
            triaged_at: draft.triaged_at,
            top_task_id: draft.top_task_id,
            completed_at: draft.completed_at,
            created_at: draft.created_at,
            updated_at: draft.updated_at,
        };
        let plan = match self.find_owned(owner, id).await? {
            Some(stored) => plan.merged_with(&stored),
            None => plan,
        };
        self.store(plan).await
    }

    /// Applies `changes` to the plan `id` of `owner`. Without `updated_at`, the server time is
    /// used.
    ///
    /// Returns [`ServiceError::Validation`] when nothing would change or the most important task
    /// is not one of `owner`, and
    /// [`ServiceError::NotFound`] when `owner` has no plan with that id.
    pub async fn patch(
        &self,
        owner: UserId,
        id: DailyPlanId,
        changes: DailyPlanChanges,
        updated_at: Option<Timestamp>,
    ) -> Result<DailyPlan, ServiceError> {
        if changes == DailyPlanChanges::default() {
            return Err(ServiceError::invalid(
                "body",
                "must change at least one of triaged_at, top_task_id, completed_at",
            ));
        }
        let stored = self
            .find_owned(owner, id)
            .await?
            .ok_or(ServiceError::NotFound(Entity::DailyPlan))?;
        let top_task_id = changes.top_task_id.applied_to(stored.top_task_id);
        self.check_top_task(owner, top_task_id).await?;
        let updated_at = updated_at
            .unwrap_or_else(|| self.clock.now())
            .max(stored.updated_at);
        self.store(DailyPlan {
            triaged_at: changes.triaged_at.or(stored.triaged_at),
            top_task_id,
            completed_at: changes.completed_at.or(stored.completed_at),
            updated_at,
            ..stored
        })
        .await
    }

    /// Returns [`ServiceError::Validation`] unless `top_task_id` is a task of `owner`. It may be
    /// deleted: the plan of a past day stays valid.
    async fn check_top_task(
        &self,
        owner: UserId,
        top_task_id: Option<TaskId>,
    ) -> Result<(), ServiceError> {
        let Some(id) = top_task_id else {
            return Ok(());
        };
        match self.tasks.find(id).await? {
            Some(task) if task.owner_id == owner => Ok(()),
            _ => Err(ServiceError::invalid(
                "top_task_id",
                "must be one of your tasks",
            )),
        }
    }

    async fn store(&self, plan: DailyPlan) -> Result<DailyPlan, ServiceError> {
        match self.plans.upsert(&plan).await? {
            WriteOutcome::Applied => Ok(plan),
            WriteOutcome::Skipped => Err(ServiceError::Conflict(Entity::DailyPlan)),
        }
    }

    /// Returns the plan `id` when it belongs to `owner`; another user's plan is reported as
    /// absent, so its existence is not revealed.
    async fn find_owned(
        &self,
        owner: UserId,
        id: DailyPlanId,
    ) -> Result<Option<DailyPlan>, ServiceError> {
        Ok(self
            .plans
            .find(id)
            .await?
            .filter(|plan| plan.owner_id == owner))
    }
}
