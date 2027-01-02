use std::sync::Arc;

use super::{Clock, Entity, ServiceError};
use crate::{
    domain::{
        Change, DailyPlan, DailyPlanChanges, DailyPlanId, LocalDate, TaskId, Timestamp, UserId,
    },
    repositories::{DailyPlanRepository, TaskRepository},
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
        self.plans
            .merge(plan)
            .await?
            .ok_or(ServiceError::Conflict(Entity::DailyPlan))
    }

    /// Applies `changes` to the plan `id` of `owner`. Without `updated_at`, the server time is
    /// used.
    ///
    /// Returns [`ServiceError::Validation`] when nothing would change or the most important task
    /// is not one of `owner`, and [`ServiceError::NotFound`] when `owner` has no plan with that id.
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
        if let Change::Set(top_task_id) = changes.top_task_id {
            self.check_top_task(owner, Some(top_task_id)).await?;
        }
        let updated_at = updated_at.unwrap_or_else(|| self.clock.now());
        self.plans
            .change(owner, id, &changes, updated_at)
            .await?
            .ok_or(ServiceError::NotFound(Entity::DailyPlan))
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
}
