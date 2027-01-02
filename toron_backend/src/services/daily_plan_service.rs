use std::sync::Arc;

use super::{Clock, Entity, ServiceError};
use crate::{
    domain::{DailyPlan, DailyPlanId, LocalDate, Timestamp, UserId},
    repositories::{DailyPlanRepository, WriteOutcome},
};

/// A daily plan as uploaded by a client. Its owner is the authenticated user, passed separately.
/// What is `None` keeps its stored value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DailyPlanDraft {
    pub day: LocalDate,
    pub triaged_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A partial change to a daily plan: only the fields that are `Some` change.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DailyPlanChanges {
    pub triaged_at: Option<Timestamp>,
}

/// Daily plan write use cases applied to uploaded client changes, on behalf of one user.
#[derive(Clone)]
pub struct DailyPlanService {
    plans: Arc<dyn DailyPlanRepository>,
    clock: Arc<dyn Clock>,
}

impl DailyPlanService {
    pub fn new(plans: Arc<dyn DailyPlanRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { plans, clock }
    }

    /// Creates the plan `id` of `owner`, or merges `draft` into it when another device created it
    /// first (see [`DailyPlan::merged_with`]).
    ///
    /// Returns [`ServiceError::Validation`] when `id` is not the one derived from `owner` and the
    /// day, or when `updated_at` is before `created_at`.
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
        let plan = DailyPlan {
            id,
            owner_id: owner,
            day: draft.day,
            triaged_at: draft.triaged_at,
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
    /// Returns [`ServiceError::Validation`] when nothing would change, and
    /// [`ServiceError::NotFound`] when `owner` has no plan with that id.
    pub async fn patch(
        &self,
        owner: UserId,
        id: DailyPlanId,
        changes: DailyPlanChanges,
        updated_at: Option<Timestamp>,
    ) -> Result<DailyPlan, ServiceError> {
        if changes == DailyPlanChanges::default() {
            return Err(ServiceError::invalid("body", "must change triaged_at"));
        }
        let stored = self
            .find_owned(owner, id)
            .await?
            .ok_or(ServiceError::NotFound(Entity::DailyPlan))?;
        let updated_at = updated_at
            .unwrap_or_else(|| self.clock.now())
            .max(stored.updated_at);
        self.store(DailyPlan {
            triaged_at: changes.triaged_at.or(stored.triaged_at),
            updated_at,
            ..stored
        })
        .await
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
